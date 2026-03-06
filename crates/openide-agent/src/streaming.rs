//! Streaming support for chat responses

use futures::Stream;
use std::pin::Pin;
use crate::StreamChunk;

/// Streaming response handler
pub struct StreamHandler {
    buffer: String,
}

impl StreamHandler {
    pub fn new() -> Self {
        Self {
            buffer: String::new(),
        }
    }
    
    /// Process a stream chunk
    pub fn process_chunk(&mut self, chunk: &StreamChunk) -> Option<String> {
        if let Some(choice) = chunk.choices.first() {
            let content = choice.delta.content.clone();
            if !content.is_empty() {
                self.buffer.push_str(&content);
                return Some(content);
            }
        }
        None
    }
    
    /// Get accumulated content
    pub fn get_content(&self) -> &str {
        &self.buffer
    }
    
    /// Clear the buffer
    pub fn clear(&mut self) {
        self.buffer.clear();
    }
}

impl Default for StreamHandler {
    fn default() -> Self {
        Self::new()
    }
}
