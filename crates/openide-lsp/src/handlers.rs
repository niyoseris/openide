//! LSP notification handlers

use std::sync::Arc;
use parking_lot::RwLock;
use crate::protocol::{Diagnostic, Position};

/// Diagnostic handler
pub type DiagnosticHandler = Box<dyn Fn(&str, Vec<Diagnostic>) + Send + Sync>;

/// Log handler
pub type LogHandler = Box<dyn Fn(&str) + Send + Sync>;

/// LSP notification handlers
pub struct NotificationHandlers {
    /// Handler for publishDiagnostics
    pub diagnostics: RwLock<Option<DiagnosticHandler>>,
    /// Handler for window/logMessage
    pub log_message: RwLock<Option<LogHandler>>,
    /// Handler for window/showMessage
    pub show_message: RwLock<Option<LogHandler>>,
}

impl NotificationHandlers {
    pub fn new() -> Self {
        Self {
            diagnostics: RwLock::new(None),
            log_message: RwLock::new(None),
            show_message: RwLock::new(None),
        }
    }
    
    /// Set diagnostic handler
    pub fn on_diagnostics(&self, handler: DiagnosticHandler) {
        *self.diagnostics.write() = Some(handler);
    }
    
    /// Set log message handler
    pub fn on_log_message(&self, handler: LogHandler) {
        *self.log_message.write() = Some(handler);
    }
    
    /// Set show message handler
    pub fn on_show_message(&self, handler: LogHandler) {
        *self.show_message.write() = Some(handler);
    }
    
    /// Handle a notification
    pub fn handle(&self, method: &str, params: &serde_json::Value) {
        match method {
            "textDocument/publishDiagnostics" => {
                if let Some(handler) = self.diagnostics.read().as_ref() {
                    if let Ok(uri) = serde_json::from_value::<String>(params["uri"].clone()) {
                        if let Ok(diagnostics) = serde_json::from_value::<Vec<Diagnostic>>(params["diagnostics"].clone()) {
                            handler(&uri, diagnostics);
                        }
                    }
                }
            }
            "window/logMessage" => {
                if let Some(handler) = self.log_message.read().as_ref() {
                    if let Some(message) = params["message"].as_str() {
                        handler(message);
                    }
                }
            }
            "window/showMessage" => {
                if let Some(handler) = self.show_message.read().as_ref() {
                    if let Some(message) = params["message"].as_str() {
                        handler(message);
                    }
                }
            }
            _ => {}
        }
    }
}

impl Default for NotificationHandlers {
    fn default() -> Self {
        Self::new()
    }
}

/// Diagnostic collection
pub struct DiagnosticCollection {
    diagnostics: RwLock<std::collections::HashMap<String, Vec<Diagnostic>>>,
}

impl DiagnosticCollection {
    pub fn new() -> Self {
        Self {
            diagnostics: RwLock::new(std::collections::HashMap::new()),
        }
    }
    
    /// Set diagnostics for a URI
    pub fn set(&self, uri: &str, diagnostics: Vec<Diagnostic>) {
        self.diagnostics.write().insert(uri.to_string(), diagnostics);
    }
    
    /// Get diagnostics for a URI
    pub fn get(&self, uri: &str) -> Vec<Diagnostic> {
        self.diagnostics.read().get(uri).cloned().unwrap_or_default()
    }
    
    /// Get all diagnostics
    pub fn get_all(&self) -> std::collections::HashMap<String, Vec<Diagnostic>> {
        self.diagnostics.read().clone()
    }
    
    /// Clear diagnostics for a URI
    pub fn clear(&self, uri: &str) {
        self.diagnostics.write().remove(uri);
    }
    
    /// Clear all diagnostics
    pub fn clear_all(&self) {
        self.diagnostics.write().clear();
    }
    
    /// Get total diagnostic count
    pub fn count(&self) -> usize {
        self.diagnostics.read().values().map(|v| v.len()).sum()
    }
    
    /// Get error count
    pub fn error_count(&self) -> usize {
        self.diagnostics.read().values()
            .flat_map(|v| v.iter())
            .filter(|d| matches!(d.severity, Some(crate::protocol::DiagnosticSeverity::Error)))
            .count()
    }
    
    /// Get warning count
    pub fn warning_count(&self) -> usize {
        self.diagnostics.read().values()
            .flat_map(|v| v.iter())
            .filter(|d| matches!(d.severity, Some(crate::protocol::DiagnosticSeverity::Warning)))
            .count()
    }
}

impl Default for DiagnosticCollection {
    fn default() -> Self {
        Self::new()
    }
}
