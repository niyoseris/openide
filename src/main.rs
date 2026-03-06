//! OpenIDE - Self-modifying Agentic IDE
//! 
//! A Rust-based IDE with AI agent integration, memory system,
//! MCP support, and self-modification capabilities.

use clap::{Parser, Subcommand};
use anyhow::Result;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod commands;

#[derive(Parser)]
#[command(name = "openide")]
#[command(about = "Self-modifying Agentic IDE", long_about = None)]
#[command(version)]
struct Cli {
    /// Enable verbose logging
    #[arg(short, long, global = true)]
    verbose: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Start the IDE server (default on port 5001)
    Start {
        /// Port to run the server on
        #[arg(short, long, default_value = "5001")]
        port: u16,
        
        /// Run in headless mode (no GUI)
        #[arg(long)]
        headless: bool,
    },
    
    /// Initialize a new OpenIDE configuration
    Init {
        /// Project directory
        #[arg(default_value = ".")]
        path: String,
    },
    
    /// Chat with the AI agent
    Chat {
        /// Initial message to send
        #[arg(short, long)]
        message: Option<String>,
        
        /// Model to use (e.g., gpt-4, claude-3-opus, gemini-pro)
        #[arg(short, long)]
        model: Option<String>,
    },
    
    /// Let the IDE modify itself
    SelfModify {
        /// Description of the modification to make
        #[arg(short, long)]
        prompt: String,
        
        /// Dry run - show changes without applying
        #[arg(long)]
        dry_run: bool,
    },
    
    /// Manage memories
    Memory {
        #[command(subcommand)]
        action: MemoryCommands,
    },
    
    /// MCP server operations
    Mcp {
        #[command(subcommand)]
        action: McpCommands,
    },
}

#[derive(Subcommand)]
enum MemoryCommands {
    /// List all memories
    List,
    
    /// Add a new memory
    Add {
        /// Memory content
        #[arg(short, long)]
        content: String,
        
        /// Memory tags (comma-separated)
        #[arg(short, long)]
        tags: Option<String>,
    },
    
    /// Search memories
    Search {
        /// Search query
        query: String,
    },
    
    /// Clear all memories
    Clear {
        /// Confirm clear
        #[arg(long)]
        yes: bool,
    },
}

#[derive(Subcommand)]
enum McpCommands {
    /// Start MCP server
    Serve {
        /// Port for MCP server
        #[arg(short, long, default_value = "5002")]
        port: u16,
    },
    
    /// List available MCP tools
    Tools,
    
    /// Call an MCP tool
    Call {
        /// Tool name
        tool: String,
        
        /// Tool arguments (JSON)
        #[arg(short, long)]
        args: Option<String>,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    
    // Initialize logging
    let log_level = if cli.verbose { "debug" } else { "info" };
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| log_level.into())
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();
    
    match cli.command {
        Commands::Start { port, headless } => {
            commands::start::execute(port, headless).await?;
        }
        Commands::Init { path } => {
            commands::init::execute(&path)?;
        }
        Commands::Chat { message, model } => {
            commands::chat::execute(message, model).await?;
        }
        Commands::SelfModify { prompt, dry_run } => {
            commands::self_modify::execute(&prompt, dry_run).await?;
        }
        Commands::Memory { action } => {
            commands::memory::execute(action).await?;
        }
        Commands::Mcp { action } => {
            commands::mcp::execute(action).await?;
        }
    }
    
    Ok(())
}
