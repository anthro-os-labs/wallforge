use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MonitorState { pub video: PathBuf }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct State {
    pub version: u32,
    pub paused: bool,
    pub fps: u32,
    #[serde(default)]
    pub monitors: BTreeMap<String, MonitorState>,
}

impl State {
    pub fn new(fps: u32) -> Self {
        Self { version: 1, paused: false, fps, monitors: BTreeMap::new() }
    }

    pub fn load(path: &Path) -> Result<Option<Self>> {
        if !path.exists() { return Ok(None); }
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read state {}", path.display()))?;
        let state: State = serde_json::from_str(&raw)
            .with_context(|| format!("invalid state JSON in {}", path.display()))?;
        Ok(Some(state))
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("cannot create {}", parent.display()))?;
        }
        std::fs::write(path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn round_trips_state() {
        let dir = std::env::temp_dir().join(format!("wallforge-state-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("state.json");
        let mut state = State::new(15);
        state.monitors.insert("HDMI-1".into(), MonitorState { video: PathBuf::from("/tmp/video.mp4") });
        state.save(&path).unwrap();
        assert_eq!(State::load(&path).unwrap().unwrap(), state);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_state_is_none() {
        let path = std::env::temp_dir().join("wallforge-missing-state.json");
        let _ = fs::remove_file(&path);
        assert!(State::load(&path).unwrap().is_none());
    }

    #[test]
    fn rejects_invalid_state() {
        let dir = std::env::temp_dir().join(format!("wallforge-bad-state-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("state.json");
        fs::write(&path, "{not-json").unwrap();
        assert!(State::load(&path).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
