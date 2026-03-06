//! Code generation using AI

use std::sync::Arc;
use openide_agent::Agent;
use crate::{Modification, Patch};
use crate::analyzer::CodebaseAnalysis;

/// Code generator
pub struct CodeGenerator {
    // Placeholder for any state
}

impl CodeGenerator {
    pub fn new() -> Self {
        Self {}
    }
    
    /// Generate a modification plan
    pub async fn generate_plan(
        &self,
        modification: &Modification,
        analysis: &CodebaseAnalysis,
        agent: Arc<Agent>,
    ) -> anyhow::Result<ModificationPlan> {
        let prompt = format!(
            r#"Analyze the codebase and create a modification plan for:
            
Type: {:?}
Request: {}

Current codebase structure:
{}

Available crates:
{}

Generate a plan listing:
1. Files to modify
2. Changes to make in each file
3. Dependencies to add (if any)
4. Tests to write (if needed)"#,
            modification.mod_type,
            modification.prompt,
            analysis.structure_summary(),
            analysis.crates.join(", ")
        );
        
        let response = agent.chat(&prompt).await?;
        
        // Parse the response into a plan
        Ok(ModificationPlan {
            files_to_modify: extract_files_from_response(&response),
            description: response,
        })
    }
    
    /// Generate patches for a modification
    pub async fn generate_patches(
        &self,
        modification: &Modification,
        agent: Arc<Agent>,
    ) -> anyhow::Result<Vec<Patch>> {
        let prompt = format!(
            r#"Generate code patches for the following modification:

Type: {:?}
Request: {}

Generate actual Rust code that implements this modification.
For each file change, provide:
- File path
- Complete new content or the specific changes

Format your response as JSON:
{{
  "patches": [
    {{
      "file_path": "path/to/file.rs",
      "patch_type": "create_file|replace_file|append|...",
      "new_content": "the code here"
    }}
  ]
}}"#,
            modification.mod_type,
            modification.prompt
        );
        
        let response = agent.chat(&prompt).await?;
        
        // Parse patches from response
        parse_patches_from_response(&response)
    }
    
    /// Generate a new feature
    pub async fn generate_feature(
        &self,
        feature_name: &str,
        description: &str,
        agent: Arc<Agent>,
    ) -> anyhow::Result<Vec<Patch>> {
        let prompt = format!(
            r#"Generate a new feature for OpenIDE:

Feature: {}
Description: {}

Create the necessary Rust code files and modifications to implement this feature.
Include:
1. Module structure
2. Public API
3. Implementation
4. Basic tests

Format as JSON patches."#,
            feature_name, description
        );
        
        let response = agent.chat(&prompt).await?;
        parse_patches_from_response(&response)
    }
    
    /// Generate a bug fix
    pub async fn generate_fix(
        &self,
        bug_description: &str,
        file_path: Option<&str>,
        agent: Arc<Agent>,
    ) -> anyhow::Result<Vec<Patch>> {
        let prompt = format!(
            r#"Generate a bug fix for OpenIDE:

Bug: {}
{}

Analyze and fix the bug. Provide the minimal changes needed.
Format as JSON patches."#,
            bug_description,
            file_path.map(|p| format!("File: {}", p)).unwrap_or_default()
        );
        
        let response = agent.chat(&prompt).await?;
        parse_patches_from_response(&response)
    }
}

impl Default for CodeGenerator {
    fn default() -> Self {
        Self::new()
    }
}

/// Modification plan
#[derive(Debug, Clone)]
pub struct ModificationPlan {
    pub files_to_modify: Vec<String>,
    pub description: String,
}

/// Safety check result
#[derive(Debug, Clone)]
pub struct SafetyResult {
    pub safe: bool,
    pub reason: String,
    pub warnings: Vec<String>,
}

// Helper functions

fn extract_files_from_response(response: &str) -> Vec<String> {
    let mut files = Vec::new();
    
    // Look for file paths in the response
    for line in response.lines() {
        if line.contains(".rs") || line.contains("Cargo.toml") {
            // Extract potential file paths
            let words: Vec<&str> = line.split_whitespace().collect();
            for word in words {
                if word.ends_with(".rs") || word.ends_with(".toml") {
                    let cleaned = word.trim_matches(|c| ":-*`".contains(c));
                    files.push(cleaned.to_string());
                }
            }
        }
    }
    
    files
}

fn parse_patches_from_response(response: &str) -> anyhow::Result<Vec<Patch>> {
    // Try to parse as JSON
    if let Ok(json) = serde_json::from_str::<serde_json::Value>(response) {
        if let Some(patches) = json.get("patches").and_then(|p| p.as_array()) {
            let mut result = Vec::new();
            for patch_val in patches {
                if let (Some(path), Some(content)) = (
                    patch_val.get("file_path").and_then(|p| p.as_str()),
                    patch_val.get("new_content").and_then(|c| c.as_str()),
                ) {
                    let patch_type = patch_val.get("patch_type")
                        .and_then(|t| t.as_str())
                        .unwrap_or("create_file");
                    
                    let patch = match patch_type {
                        "create_file" => Patch::create_file(path, content),
                        "replace_file" => Patch::replace_file(path, content),
                        "append" => Patch::append(path, content),
                        _ => Patch::create_file(path, content),
                    };
                    result.push(patch);
                }
            }
            return Ok(result);
        }
    }
    
    // Fallback: try to extract code blocks
    let mut patches = Vec::new();
    let mut current_file: Option<String> = None;
    let mut current_content = String::new();
    let mut in_code_block = false;
    
    for line in response.lines() {
        if line.starts_with("```") {
            if in_code_block {
                // End of code block
                if let Some(file) = current_file.take() {
                    patches.push(Patch::create_file(file, current_content.clone()));
                    current_content.clear();
                }
            }
            in_code_block = !in_code_block;
        } else if in_code_block {
            // Check for file path comment
            if line.starts_with("// ") && line.contains(".rs") {
                current_file = Some(line.trim_start_matches("// ").to_string());
            } else {
                current_content.push_str(line);
                current_content.push('\n');
            }
        } else if line.contains(".rs") && !in_code_block {
            // Potential file path outside code block
            let words: Vec<&str> = line.split_whitespace().collect();
            for word in words {
                if word.ends_with(".rs") {
                    current_file = Some(word.to_string());
                }
            }
        }
    }
    
    Ok(patches)
}
