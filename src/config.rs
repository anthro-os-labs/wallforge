use anyhow::{anyhow, bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const SUPPORTED_EXTENSIONS: [&str; 7] = ["mp4", "webm", "mkv", "mov", "avi", "m4v", "ogv"];
pub const VALID_FPS: [u32; 3] = [15, 30, 60];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MonitorConfig { pub video: PathBuf }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Config {
    pub fps: u32,
    #[serde(default)]
    pub fallback_wallpaper: Option<PathBuf>,
    #[serde(default)]
    pub library: Vec<PathBuf>,
    #[serde(default)]
    pub monitors: BTreeMap<String, MonitorConfig>,
}

impl Default for Config {
    fn default() -> Self {
        Self { fps: 30, fallback_wallpaper: None, library: Vec::new(), monitors: BTreeMap::new() }
    }
}

pub fn is_video(path: &Path) -> bool {
    path.is_file()
        && path.extension().and_then(|e| e.to_str())
            .map(|e| SUPPORTED_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
            .unwrap_or(false)
}

pub fn first_video_in_dir(dir: &Path) -> Result<PathBuf> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .with_context(|| format!("cannot read folder {}", dir.display()))?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|p| is_video(p))
        .collect();
    entries.sort();
    entries.into_iter().next()
        .ok_or_else(|| anyhow!("no supported video file found in {}", dir.display()))
}

pub fn validate_video(path: &Path) -> Result<PathBuf> {
    let path = path.canonicalize()
        .with_context(|| format!("cannot resolve video path {}", path.display()))?;
    if path.is_dir() {
        return first_video_in_dir(&path);
    }
    if !is_video(&path) {
        bail!("unsupported or missing video file: {}", path.display());
    }
    Ok(path)
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        if !path.exists() { return Ok(Self::default()); }
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read config {}", path.display()))?;
        let config: Config = toml::from_str(&raw)
            .with_context(|| format!("invalid TOML in {}", path.display()))?;
        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<()> {
        if !VALID_FPS.contains(&self.fps) {
            bail!("fps must be one of 15, 30 or 60, got {}", self.fps);
        }
        if let Some(wallpaper) = &self.fallback_wallpaper {
            if !wallpaper.is_file() {
                bail!("fallback_wallpaper does not exist: {}", wallpaper.display());
            }
        }
        for folder in &self.library {
            if !folder.is_dir() {
                bail!("library folder does not exist: {}", folder.display());
            }
        }
        for (monitor, monitor_config) in &self.monitors {
            validate_video(&monitor_config.video)
                .with_context(|| format!("monitor {monitor} has an invalid video"))?;
        }
        Ok(())
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("cannot create {}", parent.display()))?;
        }
        std::fs::write(path, toml::to_string_pretty(self)?)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("wallforge-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn default_config_is_valid() { Config::default().validate().unwrap(); }

    #[test]
    fn rejects_invalid_fps() {
        let mut config = Config::default();
        config.fps = 24;
        assert!(config.validate().is_err());
    }

    #[test]
    fn rejects_broken_toml() {
        let dir = temp_dir("broken");
        let path = dir.join("config.toml");
        fs::write(&path, "fps = = 30").unwrap();
        assert!(Config::load(&path).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_missing_video() {
        let mut config = Config::default();
        config.monitors.insert("DP-1".into(), MonitorConfig { video: PathBuf::from("/definitely/missing/video.mp4") });
        assert!(config.validate().is_err());
    }

    #[test]
    fn selects_first_video_from_folder() {
        let dir = temp_dir("videos");
        fs::write(dir.join("b.webm"), "").unwrap();
        fs::write(dir.join("a.mp4"), "").unwrap();
        let video = first_video_in_dir(&dir).unwrap();
        assert_eq!(video.file_name().unwrap(), "a.mp4");
        let _ = fs::remove_dir_all(&dir);
    }
}
