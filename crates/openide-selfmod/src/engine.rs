//! Self-modification engine

use std::sync::Arc;
use std::path::PathBuf;
use parking_lot::RwLock;
use openide_agent::Agent;
use crate::{Modification, ModType, ModStatus, ModId};
use crate::patch::{Patch, PatchResult};
use crate::generator::CodeGenerator;
use crate::analyzer::CodeAnalyzer;
use crate::backup::BackupManager;
use crate::safety::SafetyChecker;

/// Self-modification engine
pub struct SelfModEngine {
    /// Project root path
    root_path: PathBuf,
    /// AI agent for code generation
    agent: Arc<Agent>,
    /// Code generator
    generator: CodeGenerator,
    /// Code analyzer
    analyzer: CodeAnalyzer,
    /// Backup manager
    backup_manager: BackupManager,
    /// Safety checker
    safety_checker: SafetyChecker,
    /// Modification history
    history: RwLock<Vec<Modification>>,
    /// Configuration
    config: SelfModConfig,
}

#[derive(Debug, Clone)]
pub struct SelfModConfig {
    pub enabled: bool,
    pub require_confirmation: bool,
    pub backup_before_mod: bool,
    pub allowed_mods: Vec<ModType>,
    pub max_mods_per_session: usize,
}

impl Default for SelfModConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            require_confirmation: true,
            backup_before_mod: true,
            allowed_mods: vec![
                ModType::AddFeature,
                ModType::FixBug,
                ModType::Refactor,
                ModType::AddTool,
            ],
            max_mods_per_session: 10,
        }
    }
}

impl SelfModEngine {
    /// Create a new self-modification engine
    pub fn new(root_path: PathBuf, agent: Arc<Agent>) -> Self {
        Self {
            root_path: root_path.clone(),
            agent,
            generator: CodeGenerator::new(),
            analyzer: CodeAnalyzer::new(root_path.clone()),
            backup_manager: BackupManager::new(root_path.join(".openide/backups")),
            safety_checker: SafetyChecker::new(),
            history: RwLock::new(Vec::new()),
            config: SelfModConfig::default(),
        }
    }
    
    /// Configure the engine
    pub fn with_config(mut self, config: SelfModConfig) -> Self {
        self.config = config;
        self
    }
    
    /// Request a modification
    pub async fn request_modification(
        &self,
        mod_type: ModType,
        prompt: &str,
    ) -> anyhow::Result<ModId> {
        // Check if enabled
        if !self.config.enabled {
            anyhow::bail!("Self-modification is disabled");
        }
        
        // Check if mod type is allowed
        if !self.config.allowed_mods.contains(&mod_type) {
            anyhow::bail!("Modification type {:?} is not allowed", mod_type);
        }
        
        // Check session limit
        let session_mods = self.history.read()
            .iter()
            .filter(|m| m.status != ModStatus::RolledBack)
            .count();
        
        if session_mods >= self.config.max_mods_per_session {
            anyhow::bail!("Maximum modifications per session reached");
        }
        
        // Create modification record
        let mut modification = Modification::new(mod_type, prompt);
        
        // Analyze current codebase
        let analysis = self.analyzer.analyze().await?;
        
        // Generate modification plan using AI
        let plan = self.generator.generate_plan(&modification, &analysis, self.agent.clone()).await?;
        
        // Safety check
        let safety_result = self.safety_checker.check(&plan);
        if !safety_result.safe {
            modification.status = ModStatus::Failed;
            let reason = safety_result.reason.clone();
            modification.error = Some(safety_result.reason);
            self.history.write().push(modification.clone());
            anyhow::bail!("Safety check failed: {}", reason);
        }
        
        // Create backup if configured
        if self.config.backup_before_mod {
            let backup_path = self.backup_manager.create_backup(&plan.files_to_modify).await?;
            modification.backup_path = Some(backup_path.to_string_lossy().to_string());
        }
        
        // Store modification
        let id = modification.id.clone();
        self.history.write().push(modification);
        
        Ok(id)
    }
    
    /// Apply a pending modification
    pub async fn apply_modification(&self, id: &ModId) -> anyhow::Result<PatchResult> {
        let mut history = self.history.write();
        let modification = history.iter_mut()
            .find(|m| &m.id == id)
            .ok_or_else(|| anyhow::anyhow!("Modification not found"))?;
        
        if modification.status != ModStatus::Pending {
            anyhow::bail!("Modification is not in pending state");
        }
        
        modification.status = ModStatus::InProgress;
        
        // Generate patches
        let patches = self.generator.generate_patches(&modification, self.agent.clone()).await?;
        
        // Apply patches
        let mut result = PatchResult::default();
        for patch in patches {
            let patch_result = patch.apply(&self.root_path).await?;
            result.files_modified.extend(patch_result.files_modified);
            result.lines_added += patch_result.lines_added;
            result.lines_removed += patch_result.lines_removed;
        }
        
        modification.files_changed = result.files_modified.clone();
        modification.status = ModStatus::Applied;
        modification.applied_at = Some(chrono::Utc::now());
        
        Ok(result)
    }
    
    /// Rollback a modification
    pub async fn rollback_modification(&self, id: &ModId) -> anyhow::Result<()> {
        let mut history = self.history.write();
        let modification = history.iter_mut()
            .find(|m| &m.id == id)
            .ok_or_else(|| anyhow::anyhow!("Modification not found"))?;
        
        if modification.status != ModStatus::Applied {
            anyhow::bail!("Modification is not applied");
        }
        
        if let Some(backup_path) = &modification.backup_path {
            self.backup_manager.restore_backup(backup_path).await?;
        }
        
        modification.status = ModStatus::RolledBack;
        modification.rolled_back_at = Some(chrono::Utc::now());
        
        Ok(())
    }
    
    /// Get modification history
    pub fn get_history(&self) -> Vec<Modification> {
        self.history.read().clone()
    }
    
    /// Get a specific modification
    pub fn get_modification(&self, id: &ModId) -> Option<Modification> {
        self.history.read().iter().find(|m| &m.id == id).cloned()
    }
    
    /// Dry run - generate patches without applying
    pub async fn dry_run(
        &self,
        mod_type: ModType,
        prompt: &str,
    ) -> anyhow::Result<Vec<Patch>> {
        let modification = Modification::new(mod_type, prompt);
        self.generator.generate_patches(&modification, self.agent.clone()).await
    }
    
    /// Compile and test after modification
    pub async fn verify_modification(&self) -> anyhow::Result<bool> {
        // Run cargo check
        let output = tokio::process::Command::new("cargo")
            .arg("check")
            .current_dir(&self.root_path)
            .output()
            .await?;
        
        Ok(output.status.success())
    }
}
