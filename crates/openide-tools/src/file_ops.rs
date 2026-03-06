//! File operations

use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use openide_core::types::ToolResult;

/// File operations tool
pub struct FileOps;

impl FileOps {
    pub fn new() -> Self {
        Self
    }
    
    /// Read a file
    pub async fn read_file(&self, path: impl AsRef<Path>) -> anyhow::Result<String> {
        tokio::fs::read_to_string(path.as_ref()).await
            .map_err(|e| anyhow::anyhow!("Failed to read file: {}", e))
    }
    
    /// Write a file
    pub async fn write_file(&self, path: impl AsRef<Path>, content: &str) -> anyhow::Result<()> {
        let path = path.as_ref();
        
        // Create parent directories if needed
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        
        tokio::fs::write(path, content).await
            .map_err(|e| anyhow::anyhow!("Failed to write file: {}", e))
    }
    
    /// Append to a file
    pub async fn append_file(&self, path: impl AsRef<Path>, content: &str) -> anyhow::Result<()> {
        let path = path.as_ref();
        
        // Create parent directories if needed
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        
        let mut file = tokio::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .await?;
        
        use tokio::io::AsyncWriteExt;
        file.write_all(content.as_bytes()).await?;
        
        Ok(())
    }
    
    /// Delete a file
    pub async fn delete_file(&self, path: impl AsRef<Path>) -> anyhow::Result<()> {
        tokio::fs::remove_file(path.as_ref()).await
            .map_err(|e| anyhow::anyhow!("Failed to delete file: {}", e))
    }
    
    /// List directory contents
    pub async fn list_dir(&self, path: impl AsRef<Path>) -> anyhow::Result<Vec<DirEntry>> {
        let path = path.as_ref();
        let mut entries = Vec::new();
        
        let mut dir = tokio::fs::read_dir(path).await
            .map_err(|e| anyhow::anyhow!("Failed to read directory: {}", e))?;
        
        while let Some(entry) = dir.next_entry().await? {
            let metadata = entry.metadata().await?;
            entries.push(DirEntry {
                name: entry.file_name().to_string_lossy().to_string(),
                path: entry.path().to_string_lossy().to_string(),
                is_dir: metadata.is_dir(),
                is_file: metadata.is_file(),
                size: metadata.len(),
            });
        }
        
        Ok(entries)
    }
    
    /// Create a directory
    pub async fn create_dir(&self, path: impl AsRef<Path>) -> anyhow::Result<()> {
        tokio::fs::create_dir_all(path.as_ref()).await
            .map_err(|e| anyhow::anyhow!("Failed to create directory: {}", e))
    }
    
    /// Delete a directory
    pub async fn delete_dir(&self, path: impl AsRef<Path>) -> anyhow::Result<()> {
        tokio::fs::remove_dir_all(path.as_ref()).await
            .map_err(|e| anyhow::anyhow!("Failed to delete directory: {}", e))
    }
    
    /// Copy a file
    pub async fn copy_file(&self, from: impl AsRef<Path>, to: impl AsRef<Path>) -> anyhow::Result<()> {
        let to = to.as_ref();
        
        if let Some(parent) = to.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        
        tokio::fs::copy(from.as_ref(), to).await
            .map_err(|e| anyhow::anyhow!("Failed to copy file: {}", e))?;
        
        Ok(())
    }
    
    /// Move/rename a file
    pub async fn move_file(&self, from: impl AsRef<Path>, to: impl AsRef<Path>) -> anyhow::Result<()> {
        let to = to.as_ref();
        
        if let Some(parent) = to.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        
        tokio::fs::rename(from.as_ref(), to).await
            .map_err(|e| anyhow::anyhow!("Failed to move file: {}", e))?;
        
        Ok(())
    }
    
    /// Check if file exists
    pub async fn exists(&self, path: impl AsRef<Path>) -> bool {
        tokio::fs::try_exists(path.as_ref()).await.unwrap_or(false)
    }
    
    /// Get file info
    pub async fn get_info(&self, path: impl AsRef<Path>) -> anyhow::Result<FileInfo> {
        let path = path.as_ref();
        let metadata = tokio::fs::metadata(path).await
            .map_err(|e| anyhow::anyhow!("Failed to get file info: {}", e))?;
        
        let modified = metadata.modified()
            .ok()
            .and_then(|t| {
                let duration = t.duration_since(std::time::UNIX_EPOCH).ok()?;
                Some(chrono::DateTime::from_timestamp(duration.as_secs() as i64, duration.subsec_nanos())?)
            });
        
        Ok(FileInfo {
            path: path.to_string_lossy().to_string(),
            size: metadata.len(),
            is_dir: metadata.is_dir(),
            is_file: metadata.is_file(),
            is_readonly: metadata.permissions().readonly(),
            modified,
        })
    }
    
    /// Find files matching a pattern
    pub fn find_files(&self, root: impl AsRef<Path>, pattern: &str) -> Vec<String> {
        let root = root.as_ref();
        let mut results = Vec::new();
        
        for entry in walkdir::WalkDir::new(root)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();
            if path.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.contains(pattern))
                .unwrap_or(false)
            {
                results.push(path.to_string_lossy().to_string());
            }
        }
        
        results
    }
}

impl Default for FileOps {
    fn default() -> Self {
        Self::new()
    }
}

/// Directory entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub is_file: bool,
    pub size: u64,
}

/// File information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileInfo {
    pub path: String,
    pub size: u64,
    pub is_dir: bool,
    pub is_file: bool,
    pub is_readonly: bool,
    pub modified: Option<chrono::DateTime<chrono::Utc>>,
}
