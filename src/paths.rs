use anyhow::{Context, Result};
use std::path::PathBuf;

pub fn config_dir() -> Result<PathBuf> {
    Ok(dirs::config_dir()
        .ok_or_else(|| anyhow::anyhow!("cannot determine XDG config directory"))?
        .join("wallforge"))
}

pub fn config_path() -> Result<PathBuf> { Ok(config_dir()?.join("config.toml")) }

pub fn runtime_dir() -> Result<PathBuf> {
    Ok(dirs::runtime_dir()
        .ok_or_else(|| anyhow::anyhow!("cannot determine XDG runtime directory"))?
        .join("wallforge"))
}

pub fn state_path() -> Result<PathBuf> { Ok(runtime_dir()?.join("state.json")) }

pub fn plugin_status_path() -> Result<PathBuf> { Ok(runtime_dir()?.join("status.json")) }

pub fn ensure_runtime_dir() -> Result<PathBuf> {
    let dir = runtime_dir()?;
    std::fs::create_dir_all(&dir)
        .with_context(|| format!("cannot create runtime directory {}", dir.display()))?;
    Ok(dir)
}
