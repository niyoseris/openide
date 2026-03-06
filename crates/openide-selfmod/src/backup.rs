//! Backup management for safe modifications

use std::path::{Path, PathBuf};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Backup manager
pub struct BackupManager {
    backup_dir: PathBuf,
}

impl BackupManager {
    pub fn new(backup_dir: PathBuf) -> Self {
        Self { backup_dir }
    }
    
    /// Initialize backup directory
    pub async fn initialize(&self) -> anyhow::Result<()> {
        tokio::fs::create_dir_all(&self.backup_dir).await?;
        Ok(())
    }
    
    /// Create a backup of files
    pub async fn create_backup(&self, files: &[String]) -> anyhow::Result<PathBuf> {
        self.initialize().await?;
        
        let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
        let backup_name = format!("backup_{}", timestamp);
        let backup_path = self.backup_dir.join(&backup_name);
        
        tokio::fs::create_dir_all(&backup_path).await?;
        
        // Copy files
        for file in files {
            let source = std::env::current_dir()?.join(file);
            if source.exists() {
                let dest = backup_path.join(file);
                if let Some(parent) = dest.parent() {
                    tokio::fs::create_dir_all(parent).await?;
                }
                tokio::fs::copy(&source, &dest).await?;
            }
        }
        
        // Write manifest
        let manifest = BackupManifest {
            timestamp: Utc::now(),
            files: files.to_vec(),
        };
        let manifest_path = backup_path.join("manifest.json");
        let manifest_content = serde_json::to_string_pretty(&manifest)?;
        tokio::fs::write(&manifest_path, manifest_content).await?;
        
        Ok(backup_path)
    }
    
    /// Restore from a backup
    pub async fn restore_backup(&self, backup_path: &str) -> anyhow::Result<()> {
        let backup_dir = PathBuf::from(backup_path);
        let manifest_path = backup_dir.join("manifest.json");
        
        let manifest_content = tokio::fs::read_to_string(&manifest_path).await?;
        let manifest: BackupManifest = serde_json::from_str(&manifest_content)?;
        
        for file in &manifest.files {
            let source = backup_dir.join(file);
            let dest = std::env::current_dir()?.join(file);
            
            if source.exists() {
                if let Some(parent) = dest.parent() {
                    tokio::fs::create_dir_all(parent).await?;
                }
                tokio::fs::copy(&source, &dest).await?;
            }
        }
        
        Ok(())
    }
    
    /// List available backups
    pub async fn list_backups(&self) -> anyhow::Result<Vec<BackupInfo>> {
        let mut backups = Vec::new();
        
        if !self.backup_dir.exists() {
            return Ok(backups);
        }
        
        let mut entries = tokio::fs::read_dir(&self.backup_dir).await?;
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            if path.is_dir() {
                let manifest_path = path.join("manifest.json");
                if manifest_path.exists() {
                    if let Ok(content) = tokio::fs::read_to_string(&manifest_path).await {
                        if let Ok(manifest) = serde_json::from_str::<BackupManifest>(&content) {
                            backups.push(BackupInfo {
                                path: path.to_string_lossy().to_string(),
                                timestamp: manifest.timestamp,
                                file_count: manifest.files.len(),
                            });
                        }
                    }
                }
            }
        }
        
        // Sort by timestamp, newest first
        backups.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        
        Ok(backups)
    }
    
    /// Delete old backups (keep last N)
    pub async fn cleanup_old_backups(&self, keep_count: usize) -> anyhow::Result<usize> {
        let backups = self.list_backups().await?;
        let to_delete = backups.iter().skip(keep_count);
        let mut deleted = 0;
        
        for backup in to_delete {
            tokio::fs::remove_dir_all(&backup.path).await?;
            deleted += 1;
        }
        
        Ok(deleted)
    }
}

/// Backup manifest
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupManifest {
    pub timestamp: DateTime<Utc>,
    pub files: Vec<String>,
}

/// Backup information
#[derive(Debug, Clone)]
pub struct BackupInfo {
    pub path: String,
    pub timestamp: DateTime<Utc>,
    pub file_count: usize,
}
