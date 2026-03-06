//! Code analysis utilities

use std::path::Path;
use serde::{Deserialize, Serialize};

/// Code analyzer
pub struct CodeAnalyzer {
    // Tree-sitter parsers would go here
}

impl CodeAnalyzer {
    pub fn new() -> Self {
        Self {}
    }
    
    /// Analyze a file and return statistics
    pub fn analyze_file(&self, content: &str, language: &str) -> FileAnalysis {
        let mut analysis = FileAnalysis::default();
        
        analysis.line_count = content.lines().count();
        analysis.char_count = content.len();
        
        match language {
            "rust" => self.analyze_rust(content, &mut analysis),
            "python" => self.analyze_python(content, &mut analysis),
            "javascript" | "typescript" => self.analyze_js(content, &mut analysis),
            _ => {}
        }
        
        analysis
    }
    
    fn analyze_rust(&self, content: &str, analysis: &mut FileAnalysis) {
        for line in content.lines() {
            let trimmed = line.trim();
            
            // Count imports
            if trimmed.starts_with("use ") {
                analysis.import_count += 1;
            }
            
            // Count functions
            if trimmed.contains("fn ") && trimmed.contains('(') {
                analysis.function_count += 1;
                if trimmed.contains("async") {
                    analysis.async_function_count += 1;
                }
            }
            
            // Count structs
            if trimmed.starts_with("struct ") || trimmed.starts_with("pub struct ") {
                analysis.struct_count += 1;
            }
            
            // Count enums
            if trimmed.starts_with("enum ") || trimmed.starts_with("pub enum ") {
                analysis.enum_count += 1;
            }
            
            // Count traits
            if trimmed.starts_with("trait ") || trimmed.starts_with("pub trait ") {
                analysis.trait_count += 1;
            }
            
            // Count impls
            if trimmed.starts_with("impl ") {
                analysis.impl_count += 1;
            }
            
            // Count comments
            if trimmed.starts_with("//") || trimmed.starts_with("/*") {
                analysis.comment_lines += 1;
            }
            
            // Count tests
            if trimmed.contains("#[test]") || trimmed.contains("#[tokio::test]") {
                analysis.test_count += 1;
            }
        }
    }
    
    fn analyze_python(&self, content: &str, analysis: &mut FileAnalysis) {
        for line in content.lines() {
            let trimmed = line.trim();
            
            // Count imports
            if trimmed.starts_with("import ") || trimmed.starts_with("from ") {
                analysis.import_count += 1;
            }
            
            // Count functions
            if trimmed.starts_with("def ") || trimmed.starts_with("async def ") {
                analysis.function_count += 1;
            }
            
            // Count classes
            if trimmed.starts_with("class ") {
                analysis.class_count += 1;
            }
            
            // Count comments
            if trimmed.starts_with("#") {
                analysis.comment_lines += 1;
            }
        }
    }
    
    fn analyze_js(&self, content: &str, analysis: &mut FileAnalysis) {
        for line in content.lines() {
            let trimmed = line.trim();
            
            // Count imports
            if trimmed.starts_with("import ") || trimmed.starts_with("require(") {
                analysis.import_count += 1;
            }
            
            // Count functions
            if trimmed.contains("function ") || trimmed.contains("=>") {
                analysis.function_count += 1;
            }
            
            // Count classes
            if trimmed.starts_with("class ") {
                analysis.class_count += 1;
            }
            
            // Count comments
            if trimmed.starts_with("//") || trimmed.starts_with("/*") || trimmed.starts_with("*") {
                analysis.comment_lines += 1;
            }
        }
    }
    
    /// Detect the language of a file
    pub fn detect_language(path: &Path) -> Option<String> {
        path.extension()
            .and_then(|e| e.to_str())
            .map(|ext| match ext {
                "rs" => "rust",
                "py" => "python",
                "js" => "javascript",
                "ts" => "typescript",
                "jsx" => "javascript",
                "tsx" => "typescript",
                "go" => "go",
                "java" => "java",
                "c" => "c",
                "cpp" | "cc" | "cxx" => "cpp",
                "h" | "hpp" => "cpp",
                "rb" => "ruby",
                "php" => "php",
                "swift" => "swift",
                "kt" => "kotlin",
                "scala" => "scala",
                "lua" => "lua",
                "r" => "r",
                "sh" => "shell",
                "bash" => "shell",
                "zsh" => "shell",
                "json" => "json",
                "yaml" | "yml" => "yaml",
                "toml" => "toml",
                "xml" => "xml",
                "html" => "html",
                "css" => "css",
                "scss" => "scss",
                "md" => "markdown",
                "sql" => "sql",
                _ => ext,
            })
            .map(|s| s.to_string())
    }
    
    /// Calculate cyclomatic complexity (simplified)
    pub fn calculate_complexity(&self, content: &str) -> usize {
        let mut complexity = 1; // Base complexity
        
        for line in content.lines() {
            let trimmed = line.trim();
            
            // Decision points increase complexity
            if trimmed.starts_with("if ") || trimmed.starts_with("if(") {
                complexity += 1;
            }
            if trimmed.starts_with("else if ") || trimmed.starts_with("elif ") {
                complexity += 1;
            }
            if trimmed.starts_with("for ") || trimmed.starts_with("for(") {
                complexity += 1;
            }
            if trimmed.starts_with("while ") || trimmed.starts_with("while(") {
                complexity += 1;
            }
            if trimmed.starts_with("match ") || trimmed.starts_with("switch ") {
                complexity += 1;
            }
            if trimmed.starts_with("case ") {
                complexity += 1;
            }
            if trimmed.contains("&&") || trimmed.contains(" and ") {
                complexity += 1;
            }
            if trimmed.contains("||") || trimmed.contains(" or ") {
                complexity += 1;
            }
            if trimmed.contains('?') && trimmed.contains(':') {
                complexity += 1; // Ternary operator
            }
        }
        
        complexity
    }
    
    /// Find potential issues in code
    pub fn find_issues(&self, content: &str) -> Vec<CodeIssue> {
        let mut issues = Vec::new();
        
        for (line_num, line) in content.lines().enumerate() {
            let line_num = line_num + 1;
            
            // Check for unwrap() usage
            if line.contains(".unwrap()") {
                issues.push(CodeIssue {
                    line: line_num,
                    severity: IssueSeverity::Warning,
                    message: "Consider using proper error handling instead of unwrap()".to_string(),
                    kind: IssueKind::ErrorHandling,
                });
            }
            
            // Check for todo! or unimplemented!
            if line.contains("todo!") || line.contains("unimplemented!") {
                issues.push(CodeIssue {
                    line: line_num,
                    severity: IssueSeverity::Info,
                    message: "Unimplemented code found".to_string(),
                    kind: IssueKind::Todo,
                });
            }
            
            // Check for panic!
            if line.contains("panic!") {
                issues.push(CodeIssue {
                    line: line_num,
                    severity: IssueSeverity::Warning,
                    message: "panic!() usage found".to_string(),
                    kind: IssueKind::ErrorHandling,
                });
            }
            
            // Check for long lines
            if line.len() > 100 {
                issues.push(CodeIssue {
                    line: line_num,
                    severity: IssueSeverity::Info,
                    message: format!("Line is too long ({} chars)", line.len()),
                    kind: IssueKind::Style,
                });
            }
            
            // Check for TODO/FIXME comments
            if line.contains("TODO") || line.contains("FIXME") {
                issues.push(CodeIssue {
                    line: line_num,
                    severity: IssueSeverity::Info,
                    message: "TODO/FIXME comment found".to_string(),
                    kind: IssueKind::Todo,
                });
            }
        }
        
        issues
    }
}

impl Default for CodeAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

/// File analysis result
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FileAnalysis {
    pub line_count: usize,
    pub char_count: usize,
    pub import_count: usize,
    pub function_count: usize,
    pub async_function_count: usize,
    pub struct_count: usize,
    pub enum_count: usize,
    pub trait_count: usize,
    pub impl_count: usize,
    pub class_count: usize,
    pub comment_lines: usize,
    pub test_count: usize,
}

/// Code issue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeIssue {
    pub line: usize,
    pub severity: IssueSeverity,
    pub message: String,
    pub kind: IssueKind,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IssueSeverity {
    Error,
    Warning,
    Info,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IssueKind {
    ErrorHandling,
    Style,
    Performance,
    Security,
    Todo,
    Bug,
}
