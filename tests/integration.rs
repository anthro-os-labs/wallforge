use anyhow::Result;
use std::fs;
use std::path::PathBuf;
use wallforge::config::{Config, MonitorConfig};
use wallforge::state::{MonitorState, State};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("wallforge-it-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn add_set_pause_resume_end_to_end() -> Result<()> {
    let dir = temp_dir("flow");
    let videos = dir.join("videos");
    fs::create_dir_all(&videos)?;
    fs::write(videos.join("background.mp4"), b"fake")?;

    let config_path = dir.join("config.toml");
    let mut config = Config::default();
    config.fps = 15;
    config.library.push(videos.clone());
    config.monitors.insert("DP-1".into(), MonitorConfig { video: videos.join("background.mp4") });
    config.save(&config_path)?;

    let loaded = Config::load(&config_path)?;
    assert_eq!(loaded.fps, 15);

    let state_path = dir.join("state.json");
    let mut state = State::new(loaded.fps);
    state.monitors.insert("DP-1".into(), MonitorState { video: videos.join("background.mp4") });
    state.save(&state_path)?;

    let mut state = State::load(&state_path)?.unwrap();
    state.paused = true;
    state.save(&state_path)?;
    assert!(State::load(&state_path)?.unwrap().paused);

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn missing_video_file_is_rejected() {
    let dir = temp_dir("missing");
    let mut config = Config::default();
    config.monitors.insert("DP-1".into(), MonitorConfig { video: dir.join("missing.mp4") });
    assert!(config.validate().is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn broken_config_is_rejected() {
    let dir = temp_dir("broken");
    let config_path = dir.join("config.toml");
    fs::write(&config_path, "fps = = = 30").unwrap();
    assert!(Config::load(&config_path).is_err());
    let _ = fs::remove_dir_all(&dir);
}
