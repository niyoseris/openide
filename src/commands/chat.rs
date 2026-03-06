//! Chat command - Interactive chat with the AI agent

use anyhow::Result;
use std::sync::Arc;
use openide_core::config::AgentConfig;
use openide_agent::{Agent, ProviderType};

/// Execute the chat command
pub async fn execute(initial_message: Option<String>, model: Option<String>) -> Result<()> {
    tracing::info!("Starting chat session");
    
    // Create agent configuration
    let mut config = AgentConfig::default();
    if let Some(model_name) = model {
        config.default_model = model_name;
    }
    
    // Create agent
    let agent = Arc::new(Agent::new(config));
    
    // Check if provider is available
    if !agent.is_available().await {
        tracing::warn!("Default provider not available. Set API key environment variable:");
        tracing::warn!("  OPENAI_API_KEY for OpenAI");
        tracing::warn!("  ANTHROPIC_API_KEY for Claude");
        tracing::warn!("  GEMINI_API_KEY for Gemini");
        tracing::warn!("Or run Ollama locally for local models");
    }
    
    // Start new conversation
    agent.new_conversation("Chat Session");
    
    // If initial message provided, send it
    if let Some(message) = initial_message {
        println!("\nUser: {}", message);
        
        match agent.chat(&message).await {
            Ok(response) => {
                println!("\nAssistant: {}", response);
            }
            Err(e) => {
                tracing::error!("Error: {}", e);
            }
        }
    }
    
    // Interactive loop
    println!("\nOpenIDE Chat (type 'exit' to quit, 'help' for commands)");
    println!("Model: {}", agent.list_models().await.unwrap_or_default().join(", "));
    println!();
    
    let mut rl = rustyline::DefaultEditor::new()?;
    
    loop {
        let readline = rl.readline(">>> ");
        match readline {
            Ok(line) => {
                let line = line.trim();
                
                if line.is_empty() {
                    continue;
                }
                
                if line == "exit" || line == "quit" {
                    break;
                }
                
                if line == "help" {
                    print_help();
                    continue;
                }
                
                if line.starts_with("/model ") {
                    let model_name = line.strip_prefix("/model ").unwrap();
                    // Note: would need mutable access to change model
                    println!("Model change not yet implemented in this session");
                    continue;
                }
                
                if line.starts_with("/clear") {
                    agent.new_conversation("New Chat");
                    println!("Conversation cleared.");
                    continue;
                }
                
                // Send message to agent
                match agent.chat_with_tools(line).await {
                    Ok(response) => {
                        println!("\n{}", response);
                        println!();
                    }
                    Err(e) => {
                        tracing::error!("Error: {}", e);
                    }
                }
            }
            Err(rustyline::error::ReadlineError::Eof) => {
                break;
            }
            Err(e) => {
                tracing::error!("Error reading input: {}", e);
                break;
            }
        }
    }
    
    println!("Goodbye!");
    Ok(())
}

fn print_help() {
    println!(r#"
OpenIDE Chat Commands:
  /model <name>  - Switch to a different model
  /clear         - Clear conversation history
  /help          - Show this help message
  exit, quit     - Exit the chat

Just type your message to chat with the AI assistant.
"#);
}
