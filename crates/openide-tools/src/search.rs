//! Code search functionality

use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use regex::Regex;

/// Code search tool
pub struct CodeSearch {
    root_path: PathBuf,
}

impl CodeSearch {
    pub fn new(root_path: impl Into<PathBuf>) -> Self {
        Self {
            root_path: root_path.into(),
        }
    }
    
    /// Search for a pattern in files
    pub fn search(&self, pattern: &str, options: SearchOptions) -> anyhow::Result<Vec<SearchMatch>> {
        let regex = if options.regex {
            Regex::new(pattern)?
        } else {
            // Escape regex special characters for literal search
            Regex::new(&regex::escape(pattern))?
        };
        
        let mut matches = Vec::new();
        
        let walker = ignore::WalkBuilder::new(&self.root_path)
            .hidden(!options.include_hidden)
            .git_ignore(!options.include_gitignored)
            .build();
        
        for entry in walker.filter_map(|e| e.ok()) {
            let path = entry.path();
            
            // Skip directories
            if !path.is_file() {
                continue;
            }
            
            // Check file extension filter
            if let Some(ref exts) = options.extensions {
                let ext = path.extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("");
                if !exts.iter().any(|e| e == ext) {
                    continue;
                }
            }
            
            // Check exclude patterns
            if let Some(ref excludes) = options.excludes {
                let path_str = path.to_string_lossy();
                if excludes.iter().any(|e| path_str.contains(e)) {
                    continue;
                }
            }
            
            // Search in file
            if let Ok(content) = std::fs::read_to_string(path) {
                for (line_num, line) in content.lines().enumerate() {
                    let line_num = line_num + 1; // 1-indexed
                    
                    if options.case_sensitive {
                        if regex.is_match(line) {
                            matches.push(SearchMatch {
                                file: path.to_string_lossy().to_string(),
                                line: line_num,
                                column: 0,
                                text: line.to_string(),
                                matches: regex.find_iter(line)
                                    .map(|m| MatchRange {
                                        start: m.start(),
                                        end: m.end(),
                                    })
                                    .collect(),
                            });
                        }
                    } else {
                        let line_lower = line.to_lowercase();
                        let pattern_lower = pattern.to_lowercase();
                        if line_lower.contains(&pattern_lower) {
                            matches.push(SearchMatch {
                                file: path.to_string_lossy().to_string(),
                                line: line_num,
                                column: 0,
                                text: line.to_string(),
                                matches: vec![MatchRange {
                                    start: line_lower.find(&pattern_lower).unwrap_or(0),
                                    end: line_lower.find(&pattern_lower).unwrap_or(0) + pattern_lower.len(),
                                }],
                            });
                        }
                    }
                }
            }
        }
        
        // Limit results
        let limit = options.limit.unwrap_or(100);
        matches.truncate(limit);
        
        Ok(matches)
    }
    
    /// Search for a pattern and return surrounding context
    pub fn search_with_context(
        &self,
        pattern: &str,
        context_lines: usize,
        options: SearchOptions,
    ) -> anyhow::Result<Vec<SearchResultWithContext>> {
        let matches = self.search(pattern, options)?;
        let mut results = Vec::new();
        
        for m in matches {
            let path = PathBuf::from(&m.file);
            if let Ok(content) = std::fs::read_to_string(&path) {
                let lines: Vec<&str> = content.lines().collect();
                let line_idx = m.line.saturating_sub(1);
                
                let start = line_idx.saturating_sub(context_lines);
                let end = (line_idx + context_lines + 1).min(lines.len());
                
                let context: Vec<ContextLine> = lines[start..end]
                    .iter()
                    .enumerate()
                    .map(|(i, l)| ContextLine {
                        line: start + i + 1,
                        text: l.to_string(),
                        is_match: start + i == line_idx,
                    })
                    .collect();
                
                results.push(SearchResultWithContext {
                    file: m.file,
                    match_line: m.line,
                    context,
                });
            }
        }
        
        Ok(results)
    }
    
    /// Find files by name pattern
    pub fn find_files(&self, pattern: &str) -> Vec<String> {
        let mut results = Vec::new();
        let pattern_lower = pattern.to_lowercase();
        
        let walker = ignore::WalkBuilder::new(&self.root_path)
            .hidden(false)
            .git_ignore(true)
            .build();
        
        for entry in walker.filter_map(|e| e.ok()) {
            let path = entry.path();
            let name = path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("");
            
            if name.to_lowercase().contains(&pattern_lower) {
                results.push(path.to_string_lossy().to_string());
            }
        }
        
        results
    }
    
    /// Find all definitions (functions, structs, etc.) in a file
    pub fn find_definitions(&self, file_path: &str) -> anyhow::Result<Vec<Definition>> {
        let content = std::fs::read_to_string(file_path)?;
        let mut definitions = Vec::new();
        
        // Simple regex-based definition finding
        let func_regex = Regex::new(r"(?:pub\s+)?(?:async\s+)?fn\s+(\w+)")?;
        let struct_regex = Regex::new(r"(?:pub\s+)?struct\s+(\w+)")?;
        let enum_regex = Regex::new(r"(?:pub\s+)?enum\s+(\w+)")?;
        let trait_regex = Regex::new(r"(?:pub\s+)?trait\s+(\w+)")?;
        let impl_regex = Regex::new(r"impl\s+(?:<[^>]+>\s*)?(?:(\w+)\s+for\s+)?(\w+)")?;
        
        for (line_num, line) in content.lines().enumerate() {
            let line_num = line_num + 1;
            
            if let Some(caps) = func_regex.captures(line) {
                definitions.push(Definition {
                    name: caps[1].to_string(),
                    kind: DefinitionKind::Function,
                    line: line_num,
                });
            }
            
            if let Some(caps) = struct_regex.captures(line) {
                definitions.push(Definition {
                    name: caps[1].to_string(),
                    kind: DefinitionKind::Struct,
                    line: line_num,
                });
            }
            
            if let Some(caps) = enum_regex.captures(line) {
                definitions.push(Definition {
                    name: caps[1].to_string(),
                    kind: DefinitionKind::Enum,
                    line: line_num,
                });
            }
            
            if let Some(caps) = trait_regex.captures(line) {
                definitions.push(Definition {
                    name: caps[1].to_string(),
                    kind: DefinitionKind::Trait,
                    line: line_num,
                });
            }
            
            if let Some(caps) = impl_regex.captures(line) {
                let name = caps.get(2).map(|m| m.as_str().to_string()).unwrap_or_default();
                definitions.push(Definition {
                    name,
                    kind: DefinitionKind::Impl,
                    line: line_num,
                });
            }
        }
        
        Ok(definitions)
    }
}

impl Default for CodeSearch {
    fn default() -> Self {
        Self::new(std::env::current_dir().unwrap())
    }
}

/// Search options
#[derive(Debug, Clone, Default)]
pub struct SearchOptions {
    pub case_sensitive: bool,
    pub regex: bool,
    pub include_hidden: bool,
    pub include_gitignored: bool,
    pub extensions: Option<Vec<String>>,
    pub excludes: Option<Vec<String>>,
    pub limit: Option<usize>,
}

/// A search match
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchMatch {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub text: String,
    pub matches: Vec<MatchRange>,
}

/// Match range within a line
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchRange {
    pub start: usize,
    pub end: usize,
}

/// Search result with context
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResultWithContext {
    pub file: String,
    pub match_line: usize,
    pub context: Vec<ContextLine>,
}

/// A line in context
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextLine {
    pub line: usize,
    pub text: String,
    pub is_match: bool,
}

/// Code definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Definition {
    pub name: String,
    pub kind: DefinitionKind,
    pub line: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DefinitionKind {
    Function,
    Struct,
    Enum,
    Trait,
    Impl,
    Const,
    Static,
    Type,
}
