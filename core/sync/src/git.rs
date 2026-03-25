use std::process::Command;
use std::path::Path;
use std::fs;

pub struct GitSync {
    pub repo_url: String,
    pub local_dir: String,
}

impl GitSync {
    pub fn new(repo_url: String, local_dir: String) -> Self {
        Self { repo_url, local_dir }
    }

    pub fn init_repo(&self) -> Result<(), String> {
        let path = Path::new(&self.local_dir);
        if !path.exists() {
            fs::create_dir_all(path).map_err(|e| e.to_string())?;
        }

        // Check if git is initialized
        if !path.join(".git").exists() {
            self.run_git(&["init"])?;
            self.run_git(&["remote", "add", "origin", &self.repo_url])?;
        }
        Ok(())
    }

    pub fn pull(&self) -> Result<(), String> {
        // Try pull, handle case where branch doesn't exist yet
        let _ = self.run_git(&["fetch", "origin"]);
        self.run_git(&["pull", "origin", "main"]).or_else(|_| {
            self.run_git(&["pull", "origin", "master"])
        })
    }

    pub fn push(&self, message: &str) -> Result<(), String> {
        self.run_git(&["add", "."])?;
        
        // Check if there are changes to commit
        let status = Command::new("git")
            .args(&["status", "--porcelain"])
            .current_dir(&self.local_dir)
            .output()
            .map_err(|e| e.to_string())?;
        
        if status.stdout.is_empty() {
            return Ok(()); // Nothing to push
        }

        self.run_git(&["commit", "-m", message])?;
        
        self.run_git(&["push", "-u", "origin", "main"]).or_else(|_| {
            self.run_git(&["push", "-u", "origin", "master"])
        })
    }

    fn run_git(&self, args: &[&str]) -> Result<(), String> {
        let output = Command::new("git")
            .args(args)
            .current_dir(&self.local_dir)
            .output()
            .map_err(|e| format!("Failed to execute git: {}", e))?;

        if output.status.success() {
            Ok(())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            Err(format!("Git error: {}", stderr))
        }
    }
}
