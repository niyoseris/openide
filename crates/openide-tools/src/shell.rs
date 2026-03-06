//! Shell command execution

use std::process::Output;
use serde::{Deserialize, Serialize};

/// Shell executor
pub struct ShellExecutor {
    default_shell: String,
    default_cwd: Option<std::path::PathBuf>,
}

impl ShellExecutor {
    pub fn new() -> Self {
        Self {
            default_shell: if cfg!(windows) { "cmd".to_string() } else { "sh".to_string() },
            default_cwd: None,
        }
    }
    
    pub fn with_cwd(mut self, cwd: impl Into<std::path::PathBuf>) -> Self {
        self.default_cwd = Some(cwd.into());
        self
    }
    
    /// Execute a shell command
    pub async fn execute(&self, command: &str) -> anyhow::Result<ShellResult> {
        self.execute_in(command, self.default_cwd.clone()).await
    }
    
    /// Execute a shell command in a specific directory
    pub async fn execute_in(&self, command: &str, cwd: Option<std::path::PathBuf>) -> anyhow::Result<ShellResult> {
        let output = tokio::process::Command::new(&self.default_shell)
            .arg("-c")
            .arg(command)
            .current_dir(cwd.unwrap_or_else(|| std::env::current_dir().unwrap()))
            .output()
            .await?;
        
        Ok(ShellResult::from_output(output))
    }
    
    /// Execute and stream output
    pub async fn execute_streaming(
        &self,
        command: &str,
        mut on_line: impl FnMut(&str) + Send + 'static,
    ) -> anyhow::Result<i32> {
        let (tx, mut rx) = tokio::sync::mpsc::channel::<String>(100);
        
        let shell = self.default_shell.clone();
        let cmd = command.to_string();
        let cwd = self.default_cwd.clone();
        
        let handle = tokio::spawn(async move {
            let mut child = tokio::process::Command::new(&shell)
                .arg("-c")
                .arg(&cmd)
                .current_dir(cwd.unwrap_or_else(|| std::env::current_dir().unwrap()))
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn()?;
            
            use tokio::io::{AsyncBufReadExt, BufReader};
            
            if let Some(stdout) = child.stdout.take() {
                let reader = BufReader::new(stdout).lines();
                tokio::pin!(reader);
                while let Some(line) = reader.next_line().await? {
                    tx.send(line).await?;
                }
            }
            
            let status = child.wait().await?;
            Ok::<_, anyhow::Error>(status.code().unwrap_or(-1))
        });
        
        while let Some(line) = rx.recv().await {
            on_line(&line);
        }
        
        let exit_code = handle.await??;
        Ok(exit_code)
    }
    
    /// Execute with timeout
    pub async fn execute_with_timeout(
        &self,
        command: &str,
        timeout_secs: u64,
    ) -> anyhow::Result<ShellResult> {
        let result = tokio::time::timeout(
            std::time::Duration::from_secs(timeout_secs),
            self.execute(command)
        ).await;
        
        match result {
            Ok(r) => r,
            Err(_) => Ok(ShellResult {
                stdout: String::new(),
                stderr: String::new(),
                exit_code: -1,
                success: false,
                timed_out: true,
            }),
        }
    }
    
    /// Execute a script file
    pub async fn execute_script(&self, script_path: &str) -> anyhow::Result<ShellResult> {
        let command = if cfg!(windows) {
            format!("type {} | {}", script_path, self.default_shell)
        } else {
            format!("{} {}", self.default_shell, script_path)
        };
        
        self.execute(&command).await
    }
    
    /// Check if a command exists
    pub async fn command_exists(&self, command: &str) -> bool {
        let check_cmd = if cfg!(windows) {
            format!("where {}", command)
        } else {
            format!("which {}", command)
        };
        
        self.execute(&check_cmd).await.map(|r| r.success).unwrap_or(false)
    }
}

impl Default for ShellExecutor {
    fn default() -> Self {
        Self::new()
    }
}

/// Shell execution result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShellResult {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    pub success: bool,
    pub timed_out: bool,
}

impl ShellResult {
    fn from_output(output: Output) -> Self {
        Self {
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            exit_code: output.status.code().unwrap_or(-1),
            success: output.status.success(),
            timed_out: false,
        }
    }
}
