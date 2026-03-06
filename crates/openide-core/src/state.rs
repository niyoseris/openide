//! Global state management

use std::sync::Arc;
use parking_lot::RwLock;
use dashmap::DashMap;
use crate::types::{Conversation, Id, Project};
use crate::config::Config;
use crate::events::EventBus;

/// Global IDE state
pub struct AppState {
    /// Configuration
    pub config: RwLock<Config>,
    /// Event bus
    pub events: EventBus,
    /// Open projects
    pub projects: DashMap<Id, Project>,
    /// Active conversations
    pub conversations: DashMap<Id, Conversation>,
    /// Current active project
    pub active_project: RwLock<Option<Id>>,
    /// Current active conversation
    pub active_conversation: RwLock<Option<Id>>,
    /// Shutdown flag
    pub shutdown: RwLock<bool>,
}

impl AppState {
    pub fn new(config: Config) -> Self {
        Self {
            config: RwLock::new(config),
            events: EventBus::new(),
            projects: DashMap::new(),
            conversations: DashMap::new(),
            active_project: RwLock::new(None),
            active_conversation: RwLock::new(None),
            shutdown: RwLock::new(false),
        }
    }
    
    pub fn with_default_config() -> Self {
        Self::new(Config::default())
    }
    
    /// Create a shared state
    pub fn shared(config: Config) -> Arc<Self> {
        Arc::new(Self::new(config))
    }
    
    /// Check if shutdown requested
    pub fn is_shutdown(&self) -> bool {
        *self.shutdown.read()
    }
    
    /// Request shutdown
    pub fn request_shutdown(&self) {
        *self.shutdown.write() = true;
    }
    
    /// Get active project
    pub fn get_active_project(&self) -> Option<Project> {
        let id = self.active_project.read();
        id.as_ref()
            .and_then(|id| self.projects.get(id).map(|p| p.clone()))
    }
    
    /// Get active conversation
    pub fn get_active_conversation(&self) -> Option<Conversation> {
        let id = self.active_conversation.read();
        id.as_ref()
            .and_then(|id| self.conversations.get(id).map(|c| c.clone()))
    }
}
