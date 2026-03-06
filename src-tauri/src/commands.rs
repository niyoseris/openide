//! Tauri commands for the agentic OpenIDE system

use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;

/// Chat message format (works for both Ollama and OpenAI)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

// ─── Ollama format ───────────────────────────────────────────────────

#[derive(Debug, Serialize)]
struct OllamaRequest {
    model: String,
    messages: Vec<ChatMessage>,
    stream: bool,
}

#[derive(Debug, Deserialize)]
struct OllamaResponse {
    message: Option<OllamaMsg>,
    error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OllamaMsg {
    content: String,
}

// ─── OpenAI-compatible format ────────────────────────────────────────

#[derive(Debug, Serialize)]
struct OpenAIRequest {
    model: String,
    messages: Vec<ChatMessage>,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct OpenAIResponse {
    choices: Option<Vec<OpenAIChoice>>,
    error: Option<OpenAIError>,
}

#[derive(Debug, Deserialize)]
struct OpenAIChoice {
    message: Option<OpenAIMessage>,
}

#[derive(Debug, Deserialize)]
struct OpenAIMessage {
    content: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OpenAIError {
    message: String,
}

// ─── Agent State ─────────────────────────────────────────────────────

pub struct AgentState {
    pub conversation: Vec<ChatMessage>,
    pub phase: String,
    pub project_path: String,
    pub project_description: String,
    pub plan: Vec<PlanStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanStep {
    pub id: usize,
    pub description: String,
    pub status: String,
    pub file_path: Option<String>,
}

impl AgentState {
    pub fn new() -> Self {
        Self {
            conversation: Vec::new(),
            phase: "setup".to_string(),
            project_path: String::new(),
            project_description: String::new(),
            plan: Vec::new(),
        }
    }
}

/// Determine if provider uses OpenAI-compatible API
fn is_openai_compatible(provider: &str) -> bool {
    matches!(provider, "together" | "openrouter" | "groq" | "fireworks" | "deepinfra" | "openai")
}

/// Get the chat endpoint path for a provider
fn get_chat_path(provider: &str) -> &str {
    match provider {
        "ollama-local" => "/api/chat",
        "together" | "groq" | "fireworks" | "openai" => "/v1/chat/completions",
        "openrouter" => "/v1/chat/completions",
        "deepinfra" => "/v1/openai/chat/completions",
        "anthropic" => "/v1/messages",
        _ => "/api/chat", // default to Ollama format
    }
}

/// Send a message to LLM API (supports Ollama + OpenAI-compatible)
#[tauri::command]
pub async fn agent_chat(
    state: tauri::State<'_, Arc<Mutex<AgentState>>>,
    api_url: String,
    api_key: String,
    model: String,
    provider: Option<String>,
    message: String,
    system_prompt: Option<String>,
) -> Result<String, String> {
    let mut agent = state.lock().await;
    let provider = provider.unwrap_or_else(|| "custom".to_string());
    
    // Add system prompt if provided
    if let Some(sys) = system_prompt {
        if agent.conversation.is_empty() || agent.conversation[0].role != "system" {
            agent.conversation.insert(0, ChatMessage {
                role: "system".to_string(),
                content: sys,
            });
        } else {
            agent.conversation[0].content = sys;
        }
    }
    
    // Add user message
    agent.conversation.push(ChatMessage {
        role: "user".to_string(),
        content: message,
    });
    
    let base_url = api_url.trim_end_matches('/');
    let chat_path = get_chat_path(&provider);
    let url = format!("{}{}", base_url, chat_path);
    
    tracing::info!("Sending to {}: {} model={}", provider, url, model);
    
    let client = reqwest::Client::new();
    let content = if is_openai_compatible(&provider) {
        // OpenAI-compatible API
        let request = OpenAIRequest {
            model: model.clone(),
            messages: agent.conversation.clone(),
            stream: false,
            max_tokens: Some(4096),
        };
        
        let mut req = client.post(&url)
            .json(&request)
            .timeout(std::time::Duration::from_secs(120));
        
        if !api_key.is_empty() {
            req = req.header("Authorization", format!("Bearer {}", api_key));
        }
        
        // OpenRouter needs extra headers
        if provider == "openrouter" {
            req = req.header("HTTP-Referer", "https://openide.dev");
            req = req.header("X-Title", "OpenIDE");
        }
        
        let response = req.send().await.map_err(|e| format!("API error: {}", e))?;
        
        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(format!("API returned {}: {}", status, body));
        }
        
        let result: OpenAIResponse = response.json().await
            .map_err(|e| format!("Failed to parse response: {}", e))?;
        
        if let Some(err) = result.error {
            return Err(format!("API error: {}", err.message));
        }
        
        result.choices
            .and_then(|c| c.into_iter().next())
            .and_then(|c| c.message)
            .and_then(|m| m.content)
            .unwrap_or_else(|| "No response".to_string())
    } else {
        // Ollama API
        let request = OllamaRequest {
            model: model.clone(),
            messages: agent.conversation.clone(),
            stream: false,
        };
        
        let mut req = client.post(&url)
            .json(&request)
            .timeout(std::time::Duration::from_secs(120));
        
        if !api_key.is_empty() {
            req = req.header("Authorization", format!("Bearer {}", api_key));
        }
        
        let response = req.send().await.map_err(|e| format!("API error: {}", e))?;
        
        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(format!("API returned {}: {}", status, body));
        }
        
        let result: OllamaResponse = response.json().await
            .map_err(|e| format!("Failed to parse response: {}", e))?;
        
        if let Some(err) = result.error {
            return Err(format!("Ollama error: {}", err));
        }
        
        result.message
            .map(|m| m.content)
            .unwrap_or_else(|| "No response".to_string())
    };
    
    // Add assistant message to conversation
    agent.conversation.push(ChatMessage {
        role: "assistant".to_string(),
        content: content.clone(),
    });
    
    Ok(content)
}

/// Test API connection without affecting agent state
#[tauri::command]
pub async fn agent_test_api(
    api_url: String,
    api_key: String,
    model: String,
    provider: String,
) -> Result<String, String> {
    let base_url = api_url.trim_end_matches('/');
    let client = reqwest::Client::new();
    
    // For Ollama, check /api/tags; for OpenAI-compat, do a lightweight chat
    if provider == "ollama-local" || provider == "custom" {
        let url = format!("{}/api/tags", base_url);
        let mut req = client.get(&url).timeout(std::time::Duration::from_secs(10));
        if !api_key.is_empty() {
            req = req.header("Authorization", format!("Bearer {}", api_key));
        }
        let response = req.send().await.map_err(|e| format!("Connection failed: {}", e))?;
        if response.status().is_success() {
            Ok(format!("Connected! Endpoint responding."))
        } else {
            Err(format!("Endpoint returned: {}", response.status()))
        }
    } else {
        // OpenAI-compatible: try a minimal chat
        let chat_path = get_chat_path(&provider);
        let url = format!("{}{}", base_url, chat_path);
        
        let request = OpenAIRequest {
            model,
            messages: vec![ChatMessage { role: "user".to_string(), content: "Hi".to_string() }],
            stream: false,
            max_tokens: Some(5),
        };
        
        let mut req = client.post(&url)
            .json(&request)
            .timeout(std::time::Duration::from_secs(15));
        
        if !api_key.is_empty() {
            req = req.header("Authorization", format!("Bearer {}", api_key));
        }
        if provider == "openrouter" {
            req = req.header("HTTP-Referer", "https://openide.dev");
            req = req.header("X-Title", "OpenIDE");
        }
        
        let response = req.send().await.map_err(|e| format!("Connection failed: {}", e))?;
        if response.status().is_success() {
            Ok(format!("Connected! API key valid."))
        } else {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            Err(format!("{}: {}", status, body.chars().take(200).collect::<String>()))
        }
    }
}

/// Get current agent state
#[tauri::command]
pub async fn agent_get_state(
    state: tauri::State<'_, Arc<Mutex<AgentState>>>,
) -> Result<serde_json::Value, String> {
    let agent = state.lock().await;
    Ok(serde_json::json!({
        "phase": agent.phase,
        "project_path": agent.project_path,
        "project_description": agent.project_description,
        "plan": agent.plan,
        "message_count": agent.conversation.len(),
    }))
}

/// Set agent phase
#[tauri::command]
pub async fn agent_set_phase(
    state: tauri::State<'_, Arc<Mutex<AgentState>>>,
    phase: String,
) -> Result<(), String> {
    let mut agent = state.lock().await;
    agent.phase = phase;
    Ok(())
}

/// Set project path
#[tauri::command]
pub async fn agent_set_project(
    state: tauri::State<'_, Arc<Mutex<AgentState>>>,
    path: String,
    description: String,
) -> Result<(), String> {
    let mut agent = state.lock().await;
    agent.project_path = path;
    agent.project_description = description;
    Ok(())
}

/// Set the build plan
#[tauri::command]
pub async fn agent_set_plan(
    state: tauri::State<'_, Arc<Mutex<AgentState>>>,
    plan: Vec<PlanStep>,
) -> Result<(), String> {
    let mut agent = state.lock().await;
    agent.plan = plan;
    Ok(())
}

/// Update a plan step status
#[tauri::command]
pub async fn agent_update_step(
    state: tauri::State<'_, Arc<Mutex<AgentState>>>,
    step_id: usize,
    status: String,
) -> Result<(), String> {
    let mut agent = state.lock().await;
    if let Some(step) = agent.plan.iter_mut().find(|s| s.id == step_id) {
        step.status = status;
    }
    Ok(())
}

/// Reset agent state for a new project
#[tauri::command]
pub async fn agent_reset(
    state: tauri::State<'_, Arc<Mutex<AgentState>>>,
) -> Result<(), String> {
    let mut agent = state.lock().await;
    *agent = AgentState::new();
    Ok(())
}

/// Create a file on disk
#[tauri::command]
pub async fn agent_create_file(
    path: String,
    content: String,
) -> Result<(), String> {
    tracing::info!("Creating file: {}", path);
    
    // Create parent directories
    if let Some(parent) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Failed to create dirs: {}", e))?;
    }
    
    std::fs::write(&path, &content).map_err(|e| format!("Failed to write file: {}", e))?;
    Ok(())
}

/// Read a file from disk
#[tauri::command]
pub async fn agent_read_file(
    path: String,
) -> Result<String, String> {
    std::fs::read_to_string(&path).map_err(|e| format!("Failed to read: {}", e))
}

/// List files in a directory recursively
#[tauri::command]
pub async fn agent_list_files(
    path: String,
) -> Result<Vec<String>, String> {
    let mut files = Vec::new();
    list_files_recursive(std::path::Path::new(&path), &path, &mut files)
        .map_err(|e| format!("Failed to list: {}", e))?;
    Ok(files)
}

fn list_files_recursive(dir: &std::path::Path, base: &str, files: &mut Vec<String>) -> std::io::Result<()> {
    if dir.is_dir() {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
            
            // Skip hidden dirs and common non-essential dirs
            if name.starts_with('.') || name == "node_modules" || name == "target" || name == "__pycache__" {
                continue;
            }
            
            if path.is_dir() {
                list_files_recursive(&path, base, files)?;
            } else {
                let relative = path.strip_prefix(base).unwrap_or(&path);
                files.push(relative.to_string_lossy().to_string());
            }
        }
    }
    Ok(())
}

/// Run a shell command and return output
#[tauri::command]
pub async fn agent_run_command(
    command: String,
    cwd: String,
) -> Result<serde_json::Value, String> {
    tracing::info!("Running command: {} in {}", command, cwd);
    
    let output = tokio::process::Command::new("sh")
        .arg("-c")
        .arg(&command)
        .current_dir(&cwd)
        .output()
        .await
        .map_err(|e| format!("Failed to run: {}", e))?;
    
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    
    Ok(serde_json::json!({
        "success": output.status.success(),
        "exit_code": output.status.code(),
        "stdout": stdout,
        "stderr": stderr,
    }))
}

/// Create a directory
#[tauri::command]
pub async fn agent_create_dir(
    path: String,
) -> Result<(), String> {
    std::fs::create_dir_all(&path).map_err(|e| format!("Failed to create dir: {}", e))
}
