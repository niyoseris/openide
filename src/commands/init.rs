//! Init command - Initialize a new OpenIDE project

use anyhow::Result;
use std::path::Path;

/// Execute the init command
pub fn execute(path: &str) -> Result<()> {
    let project_path = Path::new(path);
    
    tracing::info!("Initializing OpenIDE project in {}", project_path.display());
    
    // Create project directory if it doesn't exist
    if !project_path.exists() {
        std::fs::create_dir_all(project_path)?;
    }
    
    // Create .openide directory
    let openide_dir = project_path.join(".openide");
    std::fs::create_dir_all(&openide_dir)?;
    
    // Create project configuration
    let project_config = create_project_config();
    let config_path = openide_dir.join("project.toml");
    let content = toml::to_string_pretty(&project_config)?;
    std::fs::write(&config_path, content)?;
    
    // Create memories directory
    std::fs::create_dir_all(openide_dir.join("memories"))?;
    
    // Create backups directory
    std::fs::create_dir_all(openide_dir.join("backups"))?;
    
    // Create .gitignore if it doesn't exist
    let gitignore_path = project_path.join(".gitignore");
    if !gitignore_path.exists() {
        let gitignore = r#".openide/memories/
.openide/backups/
"#;
        std::fs::write(&gitignore_path, gitignore)?;
    }
    
    tracing::info!("Project initialized successfully!");
    tracing::info!("Configuration file: {}", config_path.display());
    
    Ok(())
}

fn create_project_config() -> ProjectConfig {
    ProjectConfig {
        name: "my-project".to_string(),
        version: "0.1.0".to_string(),
        description: String::new(),
        agent: AgentConfig {
            default_provider: "openai".to_string(),
            default_model: "gpt-4".to_string(),
            system_prompt: "You are an AI assistant helping with this project.".to_string(),
        },
        memory: MemoryConfig {
            enabled: true,
            max_entries: 1000,
        },
        self_mod: SelfModConfig {
            enabled: true,
            require_confirmation: true,
        },
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct ProjectConfig {
    name: String,
    version: String,
    description: String,
    agent: AgentConfig,
    memory: MemoryConfig,
    self_mod: SelfModConfig,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct AgentConfig {
    default_provider: String,
    default_model: String,
    system_prompt: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct MemoryConfig {
    enabled: bool,
    max_entries: usize,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct SelfModConfig {
    enabled: bool,
    require_confirmation: bool,
}
