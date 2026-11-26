use crate::config::{self, Config, MonitorConfig};
use crate::paths;
use crate::state::{MonitorState, State};
use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use std::path::{Path, PathBuf};

#[derive(Parser, Debug)]
#[command(name = "wallforge", version, about = "Offline looping video wallpapers for KDE Plasma 6 on Wayland")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    Add { folder: PathBuf },
    List,
    Set { source: PathBuf, #[arg(long)] monitor: Option<String> },
    Pause,
    Resume,
    Status,
}

pub fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Command::Add { folder } => add(folder),
        Command::List => list(),
        Command::Set { source, monitor } => set(source, monitor),
        Command::Pause => set_paused(true),
        Command::Resume => set_paused(false),
        Command::Status => status(),
    }
}

fn load_or_create_config() -> Result<(Config, PathBuf)> {
    let path = paths::config_path()?;
    Ok((Config::load(&path)?, path))
}

fn add(folder: PathBuf) -> Result<()> {
    let folder = folder.canonicalize()
        .with_context(|| format!("cannot resolve folder {}", folder.display()))?;
    if !folder.is_dir() { bail!("not a folder: {}", folder.display()); }
    config::first_video_in_dir(&folder)?;
    let (mut config, path) = load_or_create_config()?;
    if !config.library.contains(&folder) { config.library.push(folder.clone()); }
    config.save(&path)?;
    println!("Added wallpaper folder: {}", folder.display());
    Ok(())
}

fn list() -> Result<()> {
    let (config, _) = load_or_create_config()?;
    println!("FPS: {}", config.fps);
    println!("Fallback wallpaper: {}", config.fallback_wallpaper.as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "Plasma default".into()));
    if config.library.is_empty() {
        println!("Library: empty");
    } else {
        println!("Library:");
        for folder in &config.library { println!("  {}", folder.display()); }
    }
    if config.monitors.is_empty() {
        println!("Monitors: none configured");
    } else {
        println!("Monitors:");
        for (name, monitor) in &config.monitors {
            println!("  {name}: {}", monitor.video.display());
        }
    }
    Ok(())
}

fn set(source: PathBuf, monitor: Option<String>) -> Result<()> {
    let video = config::validate_video(&source)?;
    let (mut config, config_path) = load_or_create_config()?;
    let monitor_name = monitor.unwrap_or_else(|| "default".into());
    config.monitors.insert(monitor_name.clone(), MonitorConfig { video: video.clone() });
    config.save(&config_path)?;

    let state_path = paths::state_path()?;
    let mut state = State::load(&state_path)?.unwrap_or_else(|| State::new(config.fps));
    state.fps = config.fps;
    state.monitors.insert(monitor_name.clone(), MonitorState { video: video.clone() });
    state.save(&state_path)?;
    println!("Set {monitor_name} wallpaper: {}", video.display());
    Ok(())
}

fn set_paused(paused: bool) -> Result<()> {
    let (config, _) = load_or_create_config()?;
    let state_path = paths::state_path()?;
    let mut state = State::load(&state_path)?.unwrap_or_else(|| State::new(config.fps));
    state.paused = paused;
    state.save(&state_path)?;
    println!("{}", if paused { "Paused" } else { "Resumed" });
    Ok(())
}

fn status() -> Result<()> {
    let (config, _) = load_or_create_config()?;
    let state_path = paths::state_path()?;
    let state = State::load(&state_path)?.unwrap_or_else(|| State::new(config.fps));
    println!("Paused: {}", state.paused);
    println!("FPS: {}", state.fps);
    if state.monitors.is_empty() {
        println!("Active wallpapers: none");
    } else {
        println!("Active wallpapers:");
        for (name, monitor) in &state.monitors {
            println!("  {name}: {}", monitor.video.display());
        }
    }
    if let Ok(status) = std::fs::read_to_string(paths::plugin_status_path()?) {
        println!("Plugin status: {}", status.trim());
    } else {
        println!("Plugin status: not reported yet");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn parses_all_commands() {
        assert!(Cli::parse_from(["wallforge", "add", "/tmp"]).is_ok());
        assert!(Cli::parse_from(["wallforge", "list"]).is_ok());
        assert!(Cli::parse_from(["wallforge", "set", "/tmp/a.mp4"]).is_ok());
        assert!(Cli::parse_from(["wallforge", "pause"]).is_ok());
        assert!(Cli::parse_from(["wallforge", "resume"]).is_ok());
        assert!(Cli::parse_from(["wallforge", "status"]).is_ok());
    }

    #[test]
    fn rejects_unknown_command() {
        assert!(Cli::try_parse_from(["wallforge", "unknown"]).is_err());
    }
}
