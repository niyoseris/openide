//! Codebase analyzer

use std::path::{Path, PathBuf};
use std::collections::HashMap;

/// Codebase analyzer
pub struct CodeAnalyzer {
    root_path: PathBuf,
}

impl CodeAnalyzer {
    pub fn new(root_path: PathBuf) -> Self {
        Self { root_path }
    }
    
    /// Analyze the entire codebase
    pub async fn analyze(&self) -> anyhow::Result<CodebaseAnalysis> {
        let mut analysis = CodebaseAnalysis::default();
        
        // Find all Rust files
        let mut rust_files = Vec::new();
        self.find_rust_files(&self.root_path.clone(), &mut rust_files).await;
        
        analysis.total_files = rust_files.len();
        
        // Analyze each file
        for file in &rust_files {
            if let Ok(content) = tokio::fs::read_to_string(file).await {
                let relative = file.strip_prefix(&self.root_path)
                    .unwrap_or(file)
                    .to_string_lossy()
                    .to_string();
                
                analysis.files.insert(relative.clone(), FileAnalysis {
                    path: relative,
                    line_count: content.lines().count(),
                    functions: count_functions(&content),
                    structs: count_structs(&content),
                    imports: count_imports(&content),
                });
            }
        }
        
        // Find crates
        analysis.crates = self.find_crates().await;
        
        // Parse Cargo.toml
        if let Ok(content) = tokio::fs::read_to_string(self.root_path.join("Cargo.toml")).await {
            analysis.dependencies = parse_dependencies(&content);
        }
        
        Ok(analysis)
    }
    
    async fn find_rust_files(&self, dir: &Path, files: &mut Vec<PathBuf>) {
        if let Ok(mut entries) = tokio::fs::read_dir(dir).await {
            while let Ok(Some(entry)) = entries.next_entry().await {
                let path = entry.path();
                
                // Skip hidden directories and target
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with('.') || name == "target" {
                    continue;
                }
                
                if path.is_dir() {
                    Box::pin(self.find_rust_files(&path, files)).await;
                } else if path.extension().map(|e| e == "rs").unwrap_or(false) {
                    files.push(path);
                }
            }
        }
    }
    
    async fn find_crates(&self) -> Vec<String> {
        let mut crates = Vec::new();
        let crates_dir = self.root_path.join("crates");
        
        if let Ok(mut entries) = tokio::fs::read_dir(&crates_dir).await {
            while let Ok(Some(entry)) = entries.next_entry().await {
                if entry.file_type().await.map(|t| t.is_dir()).unwrap_or(false) {
                    crates.push(entry.file_name().to_string_lossy().to_string());
                }
            }
        }
        
        crates
    }
    
    /// Get a summary of the codebase structure
    pub fn get_structure(&self) -> CodebaseStructure {
        CodebaseStructure {
            root: self.root_path.clone(),
            crates_dir: self.root_path.join("crates"),
            src_dir: self.root_path.join("src"),
        }
    }
}

/// Codebase analysis result
#[derive(Debug, Clone, Default)]
pub struct CodebaseAnalysis {
    pub total_files: usize,
    pub files: HashMap<String, FileAnalysis>,
    pub crates: Vec<String>,
    pub dependencies: Vec<String>,
}

impl CodebaseAnalysis {
    pub fn structure_summary(&self) -> String {
        let mut summary = String::new();
        
        summary.push_str(&format!("Total files: {}\n", self.total_files));
        summary.push_str(&format!("Crates: {}\n", self.crates.len()));
        
        for crate_name in &self.crates {
            let crate_files: Vec<_> = self.files.keys()
                .filter(|f| f.starts_with(&format!("crates/{}/", crate_name)))
                .collect();
            summary.push_str(&format!("  {}: {} files\n", crate_name, crate_files.len()));
        }
        
        summary
    }
    
    pub fn total_lines(&self) -> usize {
        self.files.values().map(|f| f.line_count).sum()
    }
    
    pub fn total_functions(&self) -> usize {
        self.files.values().map(|f| f.functions).sum()
    }
    
    pub fn total_structs(&self) -> usize {
        self.files.values().map(|f| f.structs).sum()
    }
}

/// Analysis of a single file
#[derive(Debug, Clone)]
pub struct FileAnalysis {
    pub path: String,
    pub line_count: usize,
    pub functions: usize,
    pub structs: usize,
    pub imports: usize,
}

/// Codebase structure
#[derive(Debug, Clone)]
pub struct CodebaseStructure {
    pub root: PathBuf,
    pub crates_dir: PathBuf,
    pub src_dir: PathBuf,
}

// Helper functions

fn count_functions(content: &str) -> usize {
    content.lines()
        .filter(|l| {
            let l = l.trim();
            (l.starts_with("pub fn ") || l.starts_with("fn ") || l.starts_with("async fn "))
                && l.contains('(')
        })
        .count()
}

fn count_structs(content: &str) -> usize {
    content.lines()
        .filter(|l| {
            let l = l.trim();
            l.starts_with("pub struct ") || l.starts_with("struct ")
        })
        .count()
}

fn count_imports(content: &str) -> usize {
    content.lines()
        .filter(|l| l.trim().starts_with("use "))
        .count()
}

fn parse_dependencies(content: &str) -> Vec<String> {
    let mut deps = Vec::new();
    let mut in_deps = false;
    
    for line in content.lines() {
        if line.trim() == "[dependencies]" {
            in_deps = true;
            continue;
        }
        if line.trim().starts_with('[') {
            in_deps = false;
            continue;
        }
        if in_deps && line.contains('=') {
            let name = line.split('=').next().unwrap_or("").trim();
            if !name.is_empty() && !name.starts_with("openide") {
                deps.push(name.to_string());
            }
        }
    }
    
    deps
}
