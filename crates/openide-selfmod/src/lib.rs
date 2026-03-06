//! OpenIDE Self-Modification Engine
//! 
//! Enables the IDE to modify itself: add features, fix bugs, refactor code

pub mod engine;
pub mod patch;
pub mod generator;
pub mod analyzer;
pub mod backup;
pub mod safety;

pub use engine::SelfModEngine;
pub use patch::{Patch, PatchResult, PatchType};
pub use generator::CodeGenerator;
pub use analyzer::CodeAnalyzer;
pub use backup::BackupManager;
pub use safety::SafetyChecker;

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Safety check result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafetyResult {
    pub safe: bool,
    pub reason: String,
    pub warnings: Vec<String>,
}

impl SafetyResult {
    pub fn safe() -> Self {
        Self {
            safe: true,
            reason: String::new(),
            warnings: Vec::new(),
        }
    }
    
    pub fn unsafe_with_reason(reason: String, warnings: Vec<String>) -> Self {
        Self {
            safe: false,
            reason,
            warnings,
        }
    }
}

/// Modification ID
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ModId(Uuid);

impl ModId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for ModId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for ModId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Modification status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModStatus {
    Pending,
    InProgress,
    Applied,
    RolledBack,
    Failed,
}

/// Modification type
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModType {
    AddFeature,
    FixBug,
    Refactor,
    AddTool,
    UpdateConfig,
    AddDependency,
    Custom(String),
}

/// A self-modification record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Modification {
    pub id: ModId,
    pub mod_type: ModType,
    pub prompt: String,
    pub status: ModStatus,
    pub files_changed: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub applied_at: Option<DateTime<Utc>>,
    pub rolled_back_at: Option<DateTime<Utc>>,
    pub error: Option<String>,
    pub backup_path: Option<String>,
}

impl Modification {
    pub fn new(mod_type: ModType, prompt: impl Into<String>) -> Self {
        Self {
            id: ModId::new(),
            mod_type,
            prompt: prompt.into(),
            status: ModStatus::Pending,
            files_changed: Vec::new(),
            created_at: Utc::now(),
            applied_at: None,
            rolled_back_at: None,
            error: None,
            backup_path: None,
        }
    }
}
