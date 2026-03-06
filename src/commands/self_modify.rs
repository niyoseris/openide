//! Self-modify command - Let the IDE modify itself

use anyhow::Result;
use std::sync::Arc;
use std::path::PathBuf;
use openide_core::config::AgentConfig;
use openide_agent::Agent;
use openide_selfmod::{SelfModEngine, ModType};

/// Execute the self-modify command
pub async fn execute(prompt: &str, dry_run: bool) -> Result<()> {
    tracing::info!("Self-modification requested: {}", prompt);
    
    // Determine modification type from prompt
    let mod_type = determine_mod_type(prompt);
    
    // Find project root
    let root_path = find_project_root()?;
    
    // Create agent
    let config = AgentConfig::default();
    let agent = Arc::new(Agent::new(config));
    
    // Create self-modification engine
    let engine = SelfModEngine::new(root_path, agent);
    
    if dry_run {
        tracing::info!("Dry run mode - showing changes without applying");
        
        // Generate patches without applying
        let patches = engine.dry_run(mod_type.clone(), prompt).await?;
        
        println!("\n=== Proposed Changes ===\n");
        
        for patch in &patches {
            println!("File: {}", patch.file_path);
            println!("Type: {:?}", patch.patch_type);
            println!();
            println!("---");
            println!("{}", patch.to_diff());
            println!("---");
            println!();
        }
        
        println!("{} files would be modified", patches.len());
        
        return Ok(());
    }
    
    // Request modification
    let mod_id = engine.request_modification(mod_type.clone(), prompt).await?;
    
    tracing::info!("Modification planned. ID: {}", mod_id);
    
    // Ask for confirmation
    println!("\nModification planned. Apply changes? [y/N]");
    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;
    
    if input.trim().to_lowercase() != "y" {
        tracing::info!("Modification cancelled");
        return Ok(());
    }
    
    // Apply modification
    tracing::info!("Applying modification...");
    let result = engine.apply_modification(&mod_id).await?;
    
    println!("\n=== Modification Applied ===");
    println!("Files modified: {}", result.files_modified.len());
    for file in &result.files_modified {
        println!("  - {}", file);
    }
    println!("Lines added: {}", result.lines_added);
    println!("Lines removed: {}", result.lines_removed);
    
    // Verify modification
    tracing::info!("Verifying modification...");
    if engine.verify_modification().await? {
        println!("\n✓ Modification verified successfully!");
    } else {
        println!("\n✗ Verification failed. Rolling back...");
        engine.rollback_modification(&mod_id).await?;
        println!("Rollback complete.");
    }
    
    Ok(())
}

fn determine_mod_type(prompt: &str) -> ModType {
    let prompt_lower = prompt.to_lowercase();
    
    if prompt_lower.contains("add") && (prompt_lower.contains("feature") || prompt_lower.contains("support")) {
        ModType::AddFeature
    } else if prompt_lower.contains("fix") || prompt_lower.contains("bug") {
        ModType::FixBug
    } else if prompt_lower.contains("refactor") || prompt_lower.contains("restructure") {
        ModType::Refactor
    } else if prompt_lower.contains("tool") {
        ModType::AddTool
    } else if prompt_lower.contains("dependency") || prompt_lower.contains("crate") {
        ModType::AddDependency
    } else {
        ModType::Custom("general".to_string())
    }
}

fn find_project_root() -> Result<PathBuf> {
    let mut current = std::env::current_dir()?;
    
    loop {
        if current.join("Cargo.toml").exists() {
            return Ok(current);
        }
        
        if !current.pop() {
            break;
        }
    }
    
    anyhow::bail!("Could not find project root (no Cargo.toml found)");
}
