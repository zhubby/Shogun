use shogun::game::build_history_database;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    const USAGE: &str = "Usage: build_history_db [--force] <output.sqlite>\nThe game creates and migrates its runtime database automatically. This helper requires an explicit output path and preserves existing files unless --force is supplied.";
    let mut path = None;
    let mut force = false;
    let mut positional_only = false;
    for argument in std::env::args_os().skip(1) {
        if !positional_only && argument == "--help" {
            println!("{USAGE}");
            return Ok(());
        }
        if !positional_only && argument == "--" {
            positional_only = true;
        } else if !positional_only && argument == "--force" {
            force = true;
        } else if !positional_only && argument.to_string_lossy().starts_with('-') {
            return Err(format!("Unknown option: {}\n{USAGE}", argument.to_string_lossy()).into());
        } else if path.replace(PathBuf::from(argument)).is_some() {
            return Err(USAGE.into());
        }
    }
    let path = path.ok_or(USAGE)?;
    if path.try_exists()? && !force {
        return Err(format!("Output already exists: {}. Use another path, or --force to explicitly rebuild this file.", path.display()).into());
    }
    build_history_database(&path)?;
    println!("generated {}", path.display());
    Ok(())
}
