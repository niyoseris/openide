//! OpenIDE Memory System
//! 
//! Persistent memory storage with context layers (inspired by Cerebrun)

pub mod memory;
pub mod layers;
pub mod storage;
pub mod search;

pub use memory::{Memory, MemoryEntry, MemoryMetadata};
pub use layers::{ContextLayer, LayerType};
pub use storage::MemoryStorage;
pub use search::MemorySearch;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Memory ID
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MemoryId(Uuid);

impl MemoryId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
    
    pub fn as_str(&self) -> String {
        self.0.to_string()
    }
}

impl Default for MemoryId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for MemoryId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Memory category
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryCategory {
    UserPreference,
    ProjectUpdate,
    CodeChange,
    Decision,
    Learning,
    Todo,
    Insight,
    Architecture,
    BugFix,
    Feature,
    Note,
    Conversation,
    Custom(String),
}

impl std::fmt::Display for MemoryCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UserPreference => write!(f, "user_preference"),
            Self::ProjectUpdate => write!(f, "project_update"),
            Self::CodeChange => write!(f, "code_change"),
            Self::Decision => write!(f, "decision"),
            Self::Learning => write!(f, "learning"),
            Self::Todo => write!(f, "todo"),
            Self::Insight => write!(f, "insight"),
            Self::Architecture => write!(f, "architecture"),
            Self::BugFix => write!(f, "bug_fix"),
            Self::Feature => write!(f, "feature"),
            Self::Note => write!(f, "note"),
            Self::Conversation => write!(f, "conversation"),
            Self::Custom(s) => write!(f, "{}", s),
        }
    }
}

impl std::str::FromStr for MemoryCategory {
    type Err = anyhow::Error;
    
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "user_preference" => Ok(Self::UserPreference),
            "project_update" => Ok(Self::ProjectUpdate),
            "code_change" => Ok(Self::CodeChange),
            "decision" => Ok(Self::Decision),
            "learning" => Ok(Self::Learning),
            "todo" => Ok(Self::Todo),
            "insight" => Ok(Self::Insight),
            "architecture" => Ok(Self::Architecture),
            "bug_fix" => Ok(Self::BugFix),
            "feature" => Ok(Self::Feature),
            "note" => Ok(Self::Note),
            "conversation" => Ok(Self::Conversation),
            other => Ok(Self::Custom(other.to_string())),
        }
    }
}

impl TryFrom<&str> for MemoryCategory {
    type Error = anyhow::Error;
    
    fn try_from(s: &str) -> Result<Self, Self::Error> {
        s.parse()
    }
}
