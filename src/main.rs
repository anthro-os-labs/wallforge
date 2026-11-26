use anyhow::Result;
use clap::Parser;
use wallforge::{cli, paths};

fn main() {
    if let Err(error) = real_main() {
        eprintln!("wallforge: {error:#}");
        std::process::exit(1);
    }
}

fn real_main() -> Result<()> {
    let cli = cli::Cli::parse();
    paths::ensure_runtime_dir()?;
    cli::run(cli)
}
