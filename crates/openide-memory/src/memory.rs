//! Memory types and structures

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use crate::{MemoryId, MemoryCategory};

/// A single memory entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Memory {
    pub id: MemoryId,
    pub content: String,
    pub summary: Option<String>,
    pub category: MemoryCategory,
    pub subcategory: Option<String>,
    pub tags: Vec<String>,
    pub source_project: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub metadata: MemoryMetadata,
}

impl Memory {
    /// Create a new memory
    pub fn new(content: impl Into<String>) -> Self {
        let now = Utc::now();
        Self {
            id: MemoryId::new(),
            content: content.into(),
            summary: None,
            category: MemoryCategory::Note,
            subcategory: None,
            tags: Vec::new(),
            source_project: None,
            created_at: now,
            updated_at: now,
            metadata: MemoryMetadata::default(),
        }
    }
    
    /// Set the category
    pub fn with_category(mut self, category: MemoryCategory) -> Self {
        self.category = category;
        self.updated_at = Utc::now();
        self
    }
    
    /// Set the summary
    pub fn with_summary(mut self, summary: impl Into<String>) -> Self {
        self.summary = Some(summary.into());
        self.updated_at = Utc::now();
        self
    }
    
    /// Add tags
    pub fn with_tags(mut self, tags: Vec<String>) -> Self {
        self.tags = tags;
        self.updated_at = Utc::now();
        self
    }
    
    /// Set source project
    pub fn with_project(mut self, project: impl Into<String>) -> Self {
        self.source_project = Some(project.into());
        self.updated_at = Utc::now();
        self
    }
    
    /// Update content
    pub fn update_content(&mut self, content: impl Into<String>) {
        self.content = content.into();
        self.updated_at = Utc::now();
    }
}

/// Memory metadata
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MemoryMetadata {
    /// Access count
    pub access_count: usize,
    /// Last accessed
    pub last_accessed: Option<DateTime<Utc>>,
    /// Importance score (0.0 - 1.0)
    pub importance: f32,
    /// Whether this is a pinned memory
    pub pinned: bool,
    /// Embedding vector (for semantic search)
    pub embedding: Option<Vec<f32>>,
}

/// Memory entry for storage
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryEntry {
    pub id: MemoryId,
    pub content: String,
    pub summary: Option<String>,
    pub category: String,
    pub subcategory: Option<String>,
    pub tags: String, // JSON array
    pub source_project: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub access_count: usize,
    pub importance: f32,
    pub pinned: bool,
}

impl From<Memory> for MemoryEntry {
    fn from(m: Memory) -> Self {
        Self {
            id: m.id,
            content: m.content,
            summary: m.summary,
            category: m.category.to_string(),
            subcategory: m.subcategory,
            tags: serde_json::to_string(&m.tags).unwrap_or_default(),
            source_project: m.source_project,
            created_at: m.created_at,
            updated_at: m.updated_at,
            access_count: m.metadata.access_count,
            importance: m.metadata.importance,
            pinned: m.metadata.pinned,
        }
    }
}

impl TryFrom<MemoryEntry> for Memory {
    type Error = anyhow::Error;
    
    fn try_from(e: MemoryEntry) -> Result<Self, Self::Error> {
        let tags: Vec<String> = serde_json::from_str(&e.tags)?;
        let category = MemoryCategory::try_from(e.category.as_str())?;
        
        Ok(Self {
            id: e.id,
            content: e.content,
            summary: e.summary,
            category,
            subcategory: e.subcategory,
            tags,
            source_project: e.source_project,
            created_at: e.created_at,
            updated_at: e.updated_at,
            metadata: MemoryMetadata {
                access_count: e.access_count,
                last_accessed: None,
                importance: e.importance,
                pinned: e.pinned,
                embedding: None,
            },
        })
    }
}
