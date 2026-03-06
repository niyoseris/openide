//! Event system for IDE communication

use serde::{Deserialize, Serialize};
use crate::types::Id;

/// Event types in the IDE
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// File opened
    FileOpened {
        path: String,
        content: String,
    },
    
    /// File saved
    FileSaved {
        path: String,
    },
    
    /// File modified
    FileModified {
        path: String,
        changes: Vec<FileChange>,
    },
    
    /// File closed
    FileClosed {
        path: String,
    },
    
    /// Project opened
    ProjectOpened {
        project_id: Id,
        root_path: String,
    },
    
    /// Project closed
    ProjectClosed {
        project_id: Id,
    },
    
    /// Agent message received
    AgentMessage {
        conversation_id: Id,
        message: String,
        role: String,
    },
    
    /// Tool executed
    ToolExecuted {
        tool_name: String,
        success: bool,
        duration_ms: u64,
    },
    
    /// Memory updated
    MemoryUpdated {
        action: String, // "add", "update", "delete"
        memory_id: Option<Id>,
    },
    
    /// Self-modification started
    SelfModStarted {
        prompt: String,
    },
    
    /// Self-modification completed
    SelfModCompleted {
        success: bool,
        changes: Vec<String>,
    },
    
    /// LSP diagnostics
    LspDiagnostics {
        uri: String,
        diagnostics: Vec<Diagnostic>,
    },
    
    /// Configuration changed
    ConfigChanged {
        section: String,
    },
    
    /// Error occurred
    Error {
        message: String,
        code: Option<String>,
    },
    
    /// Status update
    Status {
        message: String,
        progress: Option<f32>, // 0.0 to 1.0
    },
}

/// File change representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileChange {
    pub start_line: usize,
    pub start_col: usize,
    pub end_line: usize,
    pub end_col: usize,
    pub old_text: String,
    pub new_text: String,
}

/// Diagnostic from LSP
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Diagnostic {
    pub range: crate::types::Range,
    pub severity: DiagnosticSeverity,
    pub message: String,
    pub source: Option<String>,
    pub code: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Information,
    Hint,
}

/// Event sender trait
pub trait EventEmitter: Send + Sync {
    fn emit(&self, event: Event);
}

/// Simple in-memory event bus
pub struct EventBus {
    subscribers: parking_lot::RwLock<Vec<Box<dyn EventSubscriber>>>,
}

impl EventBus {
    pub fn new() -> Self {
        Self {
            subscribers: parking_lot::RwLock::new(Vec::new()),
        }
    }
    
    pub fn subscribe(&self, subscriber: Box<dyn EventSubscriber>) {
        self.subscribers.write().push(subscriber);
    }
    
    pub fn emit(&self, event: Event) {
        for subscriber in self.subscribers.read().iter() {
            subscriber.on_event(&event);
        }
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

/// Event subscriber trait
pub trait EventSubscriber: Send + Sync {
    fn on_event(&self, event: &Event);
}
