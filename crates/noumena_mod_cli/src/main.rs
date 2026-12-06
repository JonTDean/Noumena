mod build;

use clap::{Parser, Subcommand};
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Parser)]
#[command(
    name = "noumena-mod",
    version,
    about = "Build and test Noumena mod packages"
)]
struct Cli {
    #[command(subcommand)]
    command: Action,
}

#[derive(Subcommand)]
enum Action {
    /// Create a Rust guest project in a new directory.
    New { directory: PathBuf },
    /// Compile the Rust cdylib and admit it against the declared component interface.
    Build {
        #[arg(default_value = ".")]
        directory: PathBuf,
        #[arg(long, value_enum)]
        world: Option<build::World>,
    },
}

fn new(directory: &Path) -> Result<()> {
    const FILES: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/bundle.rs"));
    fs::create_dir(directory).map_err(|e| format!("create {}: {e}", directory.display()))?;
    for (name, bytes) in FILES {
        let path = directory.join(name);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, bytes)?;
    }
    Ok(())
}

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Action::New { directory } => new(&directory),
        Action::Build { directory, world } => build::build(&directory, world),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("noumena-mod: {e}");
            ExitCode::FAILURE
        }
    }
}
