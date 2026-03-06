//! Patch system for code modifications

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// A code patch
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Patch {
    /// File to patch
    pub file_path: String,
    /// Patch type
    pub patch_type: PatchType,
    /// Original content (for replace)
    pub old_content: Option<String>,
    /// New content
    pub new_content: String,
    /// Line range (for range-based patches)
    pub line_range: Option<(usize, usize)>,
}

/// Type of patch
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PatchType {
    /// Create a new file
    CreateFile,
    /// Delete a file
    DeleteFile,
    /// Replace entire file content
    ReplaceFile,
    /// Insert at specific line
    InsertLines,
    /// Replace lines in range
    ReplaceRange,
    /// Append to end of file
    Append,
    /// Prepend to beginning of file
    Prepend,
}

/// Result of applying patches
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PatchResult {
    pub files_modified: Vec<String>,
    pub lines_added: usize,
    pub lines_removed: usize,
}

impl Patch {
    /// Create a file creation patch
    pub fn create_file(path: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            file_path: path.into(),
            patch_type: PatchType::CreateFile,
            old_content: None,
            new_content: content.into(),
            line_range: None,
        }
    }
    
    /// Create a file replacement patch
    pub fn replace_file(path: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            file_path: path.into(),
            patch_type: PatchType::ReplaceFile,
            old_content: None,
            new_content: content.into(),
            line_range: None,
        }
    }
    
    /// Create a line insertion patch
    pub fn insert_lines(path: impl Into<String>, line: usize, content: impl Into<String>) -> Self {
        Self {
            file_path: path.into(),
            patch_type: PatchType::InsertLines,
            old_content: None,
            new_content: content.into(),
            line_range: Some((line, line)),
        }
    }
    
    /// Create a range replacement patch
    pub fn replace_range(
        path: impl Into<String>,
        start: usize,
        end: usize,
        content: impl Into<String>,
    ) -> Self {
        Self {
            file_path: path.into(),
            patch_type: PatchType::ReplaceRange,
            old_content: None,
            new_content: content.into(),
            line_range: Some((start, end)),
        }
    }
    
    /// Create an append patch
    pub fn append(path: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            file_path: path.into(),
            patch_type: PatchType::Append,
            old_content: None,
            new_content: content.into(),
            line_range: None,
        }
    }
    
    /// Apply the patch to the filesystem
    pub async fn apply(&self, root: &Path) -> anyhow::Result<PatchResult> {
        let full_path = root.join(&self.file_path);
        let mut result = PatchResult::default();
        
        match &self.patch_type {
            PatchType::CreateFile => {
                // Create parent directories
                if let Some(parent) = full_path.parent() {
                    tokio::fs::create_dir_all(parent).await?;
                }
                tokio::fs::write(&full_path, &self.new_content).await?;
                result.files_modified.push(self.file_path.clone());
                result.lines_added = self.new_content.lines().count();
            }
            
            PatchType::DeleteFile => {
                tokio::fs::remove_file(&full_path).await?;
                result.files_modified.push(self.file_path.clone());
            }
            
            PatchType::ReplaceFile => {
                let old_content = tokio::fs::read_to_string(&full_path).await?;
                result.lines_removed = old_content.lines().count();
                tokio::fs::write(&full_path, &self.new_content).await?;
                result.files_modified.push(self.file_path.clone());
                result.lines_added = self.new_content.lines().count();
            }
            
            PatchType::InsertLines => {
                let content = tokio::fs::read_to_string(&full_path).await?;
                let lines: Vec<&str> = content.lines().collect();
                let insert_line = self.line_range.unwrap_or((0, 0)).0;
                
                let mut new_lines = Vec::new();
                for (i, line) in lines.iter().enumerate() {
                    if i == insert_line {
                        new_lines.extend(self.new_content.lines().map(|s| s.to_string()));
                    }
                    new_lines.push(line.to_string());
                }
                if insert_line >= lines.len() {
                    new_lines.extend(self.new_content.lines().map(|s| s.to_string()));
                }
                
                tokio::fs::write(&full_path, new_lines.join("\n")).await?;
                result.files_modified.push(self.file_path.clone());
                result.lines_added = self.new_content.lines().count();
            }
            
            PatchType::ReplaceRange => {
                let content = tokio::fs::read_to_string(&full_path).await?;
                let lines: Vec<&str> = content.lines().collect();
                let (start, end) = self.line_range.unwrap_or((0, 0));
                
                result.lines_removed = end.saturating_sub(start);
                
                let mut new_lines = Vec::new();
                for (i, line) in lines.iter().enumerate() {
                    if i < start {
                        new_lines.push(line.to_string());
                    } else if i == start {
                        new_lines.extend(self.new_content.lines().map(|s| s.to_string()));
                    } else if i >= end {
                        new_lines.push(line.to_string());
                    }
                }
                
                result.lines_added = self.new_content.lines().count();
                tokio::fs::write(&full_path, new_lines.join("\n")).await?;
                result.files_modified.push(self.file_path.clone());
            }
            
            PatchType::Append => {
                let mut content = tokio::fs::read_to_string(&full_path).await?;
                if !content.ends_with('\n') {
                    content.push('\n');
                }
                content.push_str(&self.new_content);
                tokio::fs::write(&full_path, content).await?;
                result.files_modified.push(self.file_path.clone());
                result.lines_added = self.new_content.lines().count();
            }
            
            PatchType::Prepend => {
                let content = tokio::fs::read_to_string(&full_path).await?;
                let new_content = format!("{}\n{}", self.new_content, content);
                tokio::fs::write(&full_path, new_content).await?;
                result.files_modified.push(self.file_path.clone());
                result.lines_added = self.new_content.lines().count();
            }
        }
        
        Ok(result)
    }
    
    /// Generate a diff string
    pub fn to_diff(&self) -> String {
        let old = self.old_content.as_deref().unwrap_or("");
        let mut diff = format!("--- a/{}\n+++ b/{}\n", self.file_path, self.file_path);
        
        for (old_line, new_line) in old.lines().zip(self.new_content.lines()) {
            if old_line != new_line {
                diff.push_str(&format!("-{}\n", old_line));
                diff.push_str(&format!("+{}\n", new_line));
            } else {
                diff.push_str(&format!(" {}\n", old_line));
            }
        }
        
        // Handle remaining lines
        for line in old.lines().skip(self.new_content.lines().count()) {
            diff.push_str(&format!("-{}\n", line));
        }
        for line in self.new_content.lines().skip(old.lines().count()) {
            diff.push_str(&format!("+{}\n", line));
        }
        
        diff
    }
}
