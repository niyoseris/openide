//! Memory command - Manage memories

use anyhow::Result;
use openide_memory::{MemoryStorage, Memory, MemoryCategory};

/// Execute the memory command
pub async fn execute(action: crate::MemoryCommands) -> Result<()> {
    let storage_path = openide_core::config::Config::default().memory.storage_path;
    let storage = MemoryStorage::new(storage_path, 10000);
    storage.initialize().await?;
    
    match action {
        crate::MemoryCommands::List => {
            list_memories(&storage).await
        }
        crate::MemoryCommands::Add { content, tags } => {
            add_memory(&storage, content, tags).await
        }
        crate::MemoryCommands::Search { query } => {
            search_memories(&storage, &query).await
        }
        crate::MemoryCommands::Clear { yes } => {
            clear_memories(&storage, yes).await
        }
    }
}

async fn list_memories(storage: &MemoryStorage) -> Result<()> {
    let memories = storage.list();
    
    if memories.is_empty() {
        println!("No memories found.");
        return Ok(());
    }
    
    println!("\n=== Memories ({} total) ===\n", memories.len());
    
    for memory in memories {
        let summary = memory.summary.as_deref().unwrap_or(&memory.content);
        let truncated = if summary.len() > 60 {
            format!("{}...", &summary[..60])
        } else {
            summary.to_string()
        };
        
        println!("[{}] {} - {}", memory.id, memory.category, truncated);
        
        if !memory.tags.is_empty() {
            println!("  Tags: {}", memory.tags.join(", "));
        }
        
        println!();
    }
    
    Ok(())
}

async fn add_memory(storage: &MemoryStorage, content: String, tags: Option<String>) -> Result<()> {
    let mut memory = Memory::new(&content);
    
    memory = memory.with_category(MemoryCategory::Note);
    
    if let Some(tags_str) = tags {
        let tags: Vec<String> = tags_str.split(',')
            .map(|t| t.trim().to_string())
            .collect();
        memory = memory.with_tags(tags);
    }
    
    let id = storage.add(memory);
    
    storage.save_to_disk().await?;
    
    println!("Memory added with ID: {}", id);
    
    Ok(())
}

async fn search_memories(storage: &MemoryStorage, query: &str) -> Result<()> {
    // Simple search without MemorySearch wrapper
    let query_lower = query.to_lowercase();
    let results: Vec<_> = storage.list()
        .into_iter()
        .filter(|m| {
            m.content.to_lowercase().contains(&query_lower) ||
            m.summary.as_ref()
                .map(|s| s.to_lowercase().contains(&query_lower))
                .unwrap_or(false)
        })
        .collect();
    
    if results.is_empty() {
        println!("No memories found matching '{}'.", query);
        return Ok(());
    }
    
    println!("\n=== Search Results for '{}' ({} found) ===\n", query, results.len());
    
    for memory in results {
        println!("[{}] {}", memory.id, memory.category);
        println!("  {}", memory.content);
        
        if !memory.tags.is_empty() {
            println!("  Tags: {}", memory.tags.join(", "));
        }
        
        println!();
    }
    
    Ok(())
}

async fn clear_memories(storage: &MemoryStorage, confirmed: bool) -> Result<()> {
    if !confirmed {
        println!("Are you sure you want to clear all memories? Use --yes to confirm.");
        return Ok(());
    }
    
    let count = storage.count();
    storage.clear();
    storage.save_to_disk().await?;
    
    println!("Cleared {} memories.", count);
    
    Ok(())
}
