//! Context layers for hierarchical memory organization
//! 
//! Inspired by Cerebrun's layer system:
//! - Layer 0: General preferences (always accessible)
//! - Layer 1: Work context (projects, goals)
//! - Layer 2: Personal identity (requires permission)
//! - Layer 3: Encrypted vault (secrets, API keys)

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

/// Layer type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LayerType {
    /// Layer 0: General preferences
    Preferences = 0,
    /// Layer 1: Work context
    Work = 1,
    /// Layer 2: Personal identity
    Personal = 2,
    /// Layer 3: Encrypted vault
    Vault = 3,
}

impl LayerType {
    /// Check if this layer requires permission
    pub fn requires_permission(&self) -> bool {
        matches!(self, Self::Personal | Self::Vault)
    }
    
    /// Check if this layer is encrypted
    pub fn is_encrypted(&self) -> bool {
        matches!(self, Self::Vault)
    }
    
    /// Get layer number
    pub fn layer(&self) -> u8 {
        *self as u8
    }
    
    /// Get layer name
    pub fn name(&self) -> &'static str {
        match self {
            Self::Preferences => "Preferences",
            Self::Work => "Work",
            Self::Personal => "Personal",
            Self::Vault => "Vault",
        }
    }
}

impl TryFrom<u8> for LayerType {
    type Error = anyhow::Error;
    
    fn try_from(n: u8) -> Result<Self, Self::Error> {
        match n {
            0 => Ok(Self::Preferences),
            1 => Ok(Self::Work),
            2 => Ok(Self::Personal),
            3 => Ok(Self::Vault),
            _ => anyhow::bail!("Invalid layer number: {}", n),
        }
    }
}

/// A context layer
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextLayer {
    /// Layer type
    pub layer_type: LayerType,
    /// Layer data as key-value pairs
    pub data: HashMap<String, serde_json::Value>,
    /// Last updated
    pub updated_at: DateTime<Utc>,
}

impl ContextLayer {
    /// Create a new layer
    pub fn new(layer_type: LayerType) -> Self {
        Self {
            layer_type,
            data: HashMap::new(),
            updated_at: Utc::now(),
        }
    }
    
    /// Get a value
    pub fn get<T: for<'de> Deserialize<'de>>(&self, key: &str) -> Option<T> {
        self.data.get(key)
            .and_then(|v| serde_json::from_value(v.clone()).ok())
    }
    
    /// Set a value
    pub fn set<T: Serialize>(&mut self, key: impl Into<String>, value: T) {
        if let Ok(json) = serde_json::to_value(value) {
            self.data.insert(key.into(), json);
            self.updated_at = Utc::now();
        }
    }
    
    /// Remove a value
    pub fn remove(&mut self, key: &str) {
        self.data.remove(key);
        self.updated_at = Utc::now();
    }
    
    /// Check if key exists
    pub fn contains(&self, key: &str) -> bool {
        self.data.contains_key(key)
    }
    
    /// Get all keys
    pub fn keys(&self) -> Vec<String> {
        self.data.keys().cloned().collect()
    }
}

impl Default for ContextLayer {
    fn default() -> Self {
        Self::new(LayerType::Preferences)
    }
}

/// Layer 0: Preferences
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Preferences {
    /// Language preference
    pub language: String,
    /// Timezone
    pub timezone: String,
    /// Communication style
    pub communication_style: CommunicationStyle,
    /// Output format preference
    pub output_format: OutputFormat,
    /// Blocked topics
    pub blocked_topics: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CommunicationStyle {
    #[default]
    Concise,
    Detailed,
    Technical,
    Friendly,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum OutputFormat {
    #[default]
    Markdown,
    PlainText,
    Json,
    Html,
}

/// Layer 1: Work context
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkContext {
    /// Active projects
    pub active_projects: Vec<ProjectInfo>,
    /// Current goals
    pub current_goals: Vec<String>,
    /// Working directories
    pub working_directories: Vec<String>,
    /// Pinned memories
    pub pinned_memories: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectInfo {
    pub name: String,
    pub description: String,
    pub path: String,
    pub languages: Vec<String>,
}

/// Layer 2: Personal identity
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PersonalIdentity {
    /// Display name
    pub display_name: Option<String>,
    /// Location
    pub location: Option<String>,
    /// Interests
    pub interests: Vec<String>,
    /// Contact preferences
    pub contact_preferences: ContactPreferences,
    /// Notes about relationships
    pub relationship_notes: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContactPreferences {
    pub email: Option<String>,
    pub preferred_contact_method: String,
}

/// Layer 3: Vault (secrets)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vault {
    /// API keys (encrypted)
    pub api_keys: HashMap<String, String>,
    /// Tokens (encrypted)
    pub tokens: HashMap<String, String>,
    /// Other secrets (encrypted)
    pub secrets: HashMap<String, String>,
}

impl Default for Vault {
    fn default() -> Self {
        Self {
            api_keys: HashMap::new(),
            tokens: HashMap::new(),
            secrets: HashMap::new(),
        }
    }
}
