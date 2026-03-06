//! Memory search functionality

use crate::{Memory, MemoryCategory};
use crate::storage::MemoryStorage;

/// Memory search engine
pub struct MemorySearch {
    storage: std::sync::Arc<MemoryStorage>,
}

impl MemorySearch {
    pub fn new(storage: std::sync::Arc<MemoryStorage>) -> Self {
        Self { storage }
    }
    
    /// Search memories by content
    pub fn search_content(&self, query: &str) -> Vec<Memory> {
        let query_lower = query.to_lowercase();
        self.storage.list()
            .into_iter()
            .filter(|m| {
                m.content.to_lowercase().contains(&query_lower) ||
                m.summary.as_ref()
                    .map(|s| s.to_lowercase().contains(&query_lower))
                    .unwrap_or(false)
            })
            .collect()
    }
    
    /// Search by keyword (exact match in tags or content)
    pub fn search_keyword(&self, keyword: &str) -> Vec<Memory> {
        self.storage.list()
            .into_iter()
            .filter(|m| {
                m.tags.iter().any(|t| t == keyword) ||
                m.content.contains(keyword)
            })
            .collect()
    }
    
    /// Search by category
    pub fn search_category(&self, category: &MemoryCategory) -> Vec<Memory> {
        self.storage.list_by_category(category)
    }
    
    /// Search by tags
    pub fn search_tags(&self, tags: &[String]) -> Vec<Memory> {
        self.storage.list_by_tags(tags)
    }
    
    /// Search by project
    pub fn search_project(&self, project: &str) -> Vec<Memory> {
        self.storage.list()
            .into_iter()
            .filter(|m| {
                m.source_project.as_ref()
                    .map(|p| p == project)
                    .unwrap_or(false)
            })
            .collect()
    }
    
    /// Combined search with filters
    pub fn search(
        &self,
        query: Option<&str>,
        category: Option<&MemoryCategory>,
        tags: Option<&[String]>,
        project: Option<&str>,
    ) -> Vec<Memory> {
        let mut results = self.storage.list();
        
        // Filter by query
        if let Some(q) = query {
            let q_lower = q.to_lowercase();
            results.retain(|m| {
                m.content.to_lowercase().contains(&q_lower) ||
                m.summary.as_ref()
                    .map(|s| s.to_lowercase().contains(&q_lower))
                    .unwrap_or(false)
            });
        }
        
        // Filter by category
        if let Some(cat) = category {
            results.retain(|m| &m.category == cat);
        }
        
        // Filter by tags
        if let Some(ts) = tags {
            results.retain(|m| ts.iter().any(|t| m.tags.contains(t)));
        }
        
        // Filter by project
        if let Some(proj) = project {
            results.retain(|m| {
                m.source_project.as_ref()
                    .map(|p| p == proj)
                    .unwrap_or(false)
            });
        }
        
        // Sort by importance and access count
        results.sort_by(|a, b| {
            let score_a = a.metadata.importance + (a.metadata.access_count as f32 * 0.1);
            let score_b = b.metadata.importance + (b.metadata.access_count as f32 * 0.1);
            score_b.partial_cmp(&score_a).unwrap_or(std::cmp::Ordering::Equal)
        });
        
        results
    }
    
    /// Semantic search (requires embeddings)
    pub fn semantic_search(&self, _query: &str, _limit: usize) -> Vec<Memory> {
        // TODO: Implement semantic search with embeddings
        // For now, fall back to content search
        self.storage.list()
    }
    
    /// Get recent memories
    pub fn recent(&self, limit: usize) -> Vec<Memory> {
        let mut memories = self.storage.list();
        memories.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        memories.into_iter().take(limit).collect()
    }
    
    /// Get most important memories
    pub fn important(&self, limit: usize) -> Vec<Memory> {
        let mut memories = self.storage.list();
        memories.sort_by(|a, b| {
            b.metadata.importance.partial_cmp(&a.metadata.importance)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        memories.into_iter().take(limit).collect()
    }
    
    /// Get most accessed memories
    pub fn most_accessed(&self, limit: usize) -> Vec<Memory> {
        let mut memories = self.storage.list();
        memories.sort_by(|a, b| {
            b.metadata.access_count.cmp(&a.metadata.access_count)
        });
        memories.into_iter().take(limit).collect()
    }
}
