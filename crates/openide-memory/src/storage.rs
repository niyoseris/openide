//! Persistent memory storage

use std::path::{Path, PathBuf};
use std::sync::Arc;
use parking_lot::RwLock;
use dashmap::DashMap;
use chrono::Utc;
use crate::{MemoryId, MemoryCategory};
use crate::memory::{Memory, MemoryEntry};
use crate::layers::{ContextLayer, LayerType};

/// Memory storage backend
pub struct MemoryStorage {
    /// Storage path
    path: PathBuf,
    /// In-memory cache
    cache: DashMap<MemoryId, Memory>,
    /// Context layers
    layers: RwLock<Vec<ContextLayer>>,
    /// Maximum entries
    max_entries: usize,
}

impl MemoryStorage {
    /// Create a new memory storage
    pub fn new(path: impl Into<PathBuf>, max_entries: usize) -> Self {
        let path = path.into();
        
        // Initialize layers
        let layers = vec![
            ContextLayer::new(LayerType::Preferences),
            ContextLayer::new(LayerType::Work),
            ContextLayer::new(LayerType::Personal),
            ContextLayer::new(LayerType::Vault),
        ];
        
        Self {
            path,
            cache: DashMap::new(),
            layers: RwLock::new(layers),
            max_entries,
        }
    }
    
    /// Initialize storage (create directories, load from disk)
    pub async fn initialize(&self) -> anyhow::Result<()> {
        tokio::fs::create_dir_all(&self.path).await?;
        self.load_from_disk().await
    }
    
    /// Add a memory
    pub fn add(&self, memory: Memory) -> MemoryId {
        let id = memory.id.clone();
        self.cache.insert(id.clone(), memory);
        id
    }
    
    /// Get a memory by ID
    pub fn get(&self, id: &MemoryId) -> Option<Memory> {
        self.cache.get(id).map(|m| {
            // Update access count
            let mut mem = m.clone();
            mem.metadata.access_count += 1;
            mem.metadata.last_accessed = Some(Utc::now());
            mem
        })
    }
    
    /// Update a memory
    pub fn update(&self, id: &MemoryId, content: impl Into<String>) -> bool {
        if let Some(mut mem) = self.cache.get_mut(id) {
            mem.update_content(content);
            true
        } else {
            false
        }
    }
    
    /// Delete a memory
    pub fn delete(&self, id: &MemoryId) -> bool {
        self.cache.remove(id).is_some()
    }
    
    /// List all memories
    pub fn list(&self) -> Vec<Memory> {
        self.cache.iter().map(|m| m.clone()).collect()
    }
    
    /// List memories by category
    pub fn list_by_category(&self, category: &MemoryCategory) -> Vec<Memory> {
        self.cache.iter()
            .filter(|m| &m.category == category)
            .map(|m| m.clone())
            .collect()
    }
    
    /// List memories by tags
    pub fn list_by_tags(&self, tags: &[String]) -> Vec<Memory> {
        self.cache.iter()
            .filter(|m| tags.iter().any(|t| m.tags.contains(t)))
            .map(|m| m.clone())
            .collect()
    }
    
    /// Get context layer
    pub fn get_layer(&self, layer_type: LayerType) -> ContextLayer {
        let layers = self.layers.read();
        layers.get(layer_type.layer() as usize)
            .cloned()
            .unwrap_or_else(|| ContextLayer::new(layer_type))
    }
    
    /// Update context layer
    pub fn update_layer(&self, layer_type: LayerType, layer: ContextLayer) {
        let mut layers = self.layers.write();
        if let Some(l) = layers.get_mut(layer_type.layer() as usize) {
            *l = layer;
        }
    }
    
    /// Get pinned memories
    pub fn get_pinned(&self) -> Vec<Memory> {
        self.cache.iter()
            .filter(|m| m.metadata.pinned)
            .map(|m| m.clone())
            .collect()
    }
    
    /// Pin a memory
    pub fn pin(&self, id: &MemoryId) -> bool {
        if let Some(mut mem) = self.cache.get_mut(id) {
            mem.metadata.pinned = true;
            true
        } else {
            false
        }
    }
    
    /// Unpin a memory
    pub fn unpin(&self, id: &MemoryId) -> bool {
        if let Some(mut mem) = self.cache.get_mut(id) {
            mem.metadata.pinned = false;
            true
        } else {
            false
        }
    }
    
    /// Get memory count
    pub fn count(&self) -> usize {
        self.cache.len()
    }
    
    /// Clear all memories
    pub fn clear(&self) {
        self.cache.clear();
    }
    
    /// Save to disk
    pub async fn save_to_disk(&self) -> anyhow::Result<()> {
        let memories: Vec<MemoryEntry> = self.cache.iter()
            .map(|m| m.clone().into())
            .collect();
        
        let content = serde_json::to_string_pretty(&memories)?;
        let path = self.path.join("memories.json");
        tokio::fs::write(path, content).await?;
        
        // Save layers
        let layers: Vec<ContextLayer> = self.layers.read().clone();
        let layers_content = serde_json::to_string_pretty(&layers)?;
        let layers_path = self.path.join("layers.json");
        tokio::fs::write(layers_path, layers_content).await?;
        
        Ok(())
    }
    
    /// Load from disk
    pub async fn load_from_disk(&self) -> anyhow::Result<()> {
        let path = self.path.join("memories.json");
        
        if tokio::fs::try_exists(&path).await.unwrap_or(false) {
            let content = tokio::fs::read_to_string(&path).await?;
            let entries: Vec<MemoryEntry> = serde_json::from_str(&content)?;
            
            for entry in entries {
                if let Ok(memory) = Memory::try_from(entry) {
                    self.cache.insert(memory.id.clone(), memory);
                }
            }
        }
        
        // Load layers
        let layers_path = self.path.join("layers.json");
        if tokio::fs::try_exists(&layers_path).await.unwrap_or(false) {
            let content = tokio::fs::read_to_string(&layers_path).await?;
            let layers: Vec<ContextLayer> = serde_json::from_str(&content)?;
            *self.layers.write() = layers;
        }
        
        Ok(())
    }
    
    /// Create a shared storage
    pub fn shared(path: impl Into<PathBuf>, max_entries: usize) -> Arc<Self> {
        Arc::new(Self::new(path, max_entries))
    }
}
