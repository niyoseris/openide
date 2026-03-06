//! Safety checker for self-modifications

use crate::generator::ModificationPlan;
use crate::SafetyResult;

/// Safety checker
pub struct SafetyChecker {
    dangerous_patterns: Vec<String>,
    protected_files: Vec<String>,
}

impl SafetyChecker {
    pub fn new() -> Self {
        Self {
            dangerous_patterns: vec![
                "std::process::Command".to_string(),
                "std::fs::remove_dir_all".to_string(),
                "std::fs::remove_file".to_string(),
                "unsafe".to_string(),
                "unwrap()".to_string(), // Should use proper error handling
            ],
            protected_files: vec![
                "Cargo.toml".to_string(),
                ".git/config".to_string(),
            ],
        }
    }
    
    /// Check if a modification plan is safe
    pub fn check(&self, plan: &ModificationPlan) -> SafetyResult {
        let mut warnings = Vec::new();
        let mut errors = Vec::new();
        
        // Check for dangerous patterns in the plan
        for pattern in &self.dangerous_patterns {
            if plan.description.contains(pattern) {
                warnings.push(format!("Plan contains potentially dangerous pattern: {}", pattern));
            }
        }
        
        // Check for protected files
        for file in &plan.files_to_modify {
            for protected in &self.protected_files {
                if file.contains(protected) {
                    errors.push(format!("Cannot modify protected file: {}", file));
                }
            }
        }
        
        // Check for reasonable scope
        if plan.files_to_modify.len() > 20 {
            warnings.push("Modification affects many files (>20). Consider breaking into smaller changes.".to_string());
        }
        
        // Check for critical files
        let critical_files = ["main.rs", "lib.rs"];
        for file in &plan.files_to_modify {
            for critical in critical_files {
                if file.ends_with(critical) {
                    warnings.push(format!("Modifying critical file: {}", file));
                }
            }
        }
        
        let safe = errors.is_empty();
        let reason = if !errors.is_empty() {
            errors.join("; ")
        } else {
            String::new()
        };
        
        SafetyResult {
            safe,
            reason,
            warnings,
        }
    }
    
    /// Add a dangerous pattern
    pub fn add_dangerous_pattern(&mut self, pattern: String) {
        self.dangerous_patterns.push(pattern);
    }
    
    /// Add a protected file
    pub fn add_protected_file(&mut self, file: String) {
        self.protected_files.push(file);
    }
    
    /// Validate generated code
    pub fn validate_code(&self, code: &str) -> SafetyResult {
        let mut warnings = Vec::new();
        let mut errors = Vec::new();
        
        // Check for dangerous patterns
        for pattern in &self.dangerous_patterns {
            if code.contains(pattern) {
                match pattern.as_str() {
                    "unsafe" => {
                        warnings.push("Code contains unsafe block. Review carefully.".to_string());
                    }
                    "std::fs::remove_dir_all" | "std::fs::remove_file" => {
                        errors.push(format!("Code contains destructive operation: {}", pattern));
                    }
                    "unwrap()" => {
                        warnings.push("Code uses unwrap(). Consider proper error handling.".to_string());
                    }
                    _ => {
                        warnings.push(format!("Code contains pattern: {}", pattern));
                    }
                }
            }
        }
        
        // Check for infinite loops
        if code.contains("loop {") && !code.contains("break") {
            warnings.push("Potential infinite loop detected (loop without break)".to_string());
        }
        
        // Check for proper error handling
        if code.contains("fn ") && !code.contains("Result") && !code.contains("anyhow") {
            warnings.push("Functions should return Result for proper error handling".to_string());
        }
        
        let safe = errors.is_empty();
        let reason = if !errors.is_empty() {
            errors.join("; ")
        } else {
            String::new()
        };
        
        SafetyResult {
            safe,
            reason,
            warnings,
        }
    }
}

impl Default for SafetyChecker {
    fn default() -> Self {
        Self::new()
    }
}
