mod build;
mod runtime;

use clap::{Args, Parser, Subcommand};
use noumena_mod_cli::{archive, new};
use noumena_mod_host::package::Package;
use std::{error::Error, path::PathBuf, process::ExitCode};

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
        /// Guest Cargo.toml relative to the package directory.
        #[arg(long, default_value = "Cargo.toml")]
        manifest_path: PathBuf,
    },
    /// Validate and archive only the declared package files.
    Package {
        #[command(flatten)]
        source: Source,
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Replay the installed component in two independent deterministic colonies.
    Test(Source),
}

#[derive(Args)]
struct Source {
    #[arg(default_value = ".")]
    path: PathBuf,
    /// Additional package roots. The game base is included automatically.
    #[arg(long = "dependency")]
    dependencies: Vec<PathBuf>,
}

fn package(source: &Source, output: Option<PathBuf>) -> Result<()> {
    let pkg = Package::load(&source.path)?;
    let set = runtime::candidate(&pkg, &source.dependencies)?;
    // Admit geometry, Wasm interfaces and runtime starts before publishing package bytes.
    noumena_sim::world::modding::session::session_runtime(&set)?;
    let output = output.unwrap_or_else(|| {
        PathBuf::from(format!(
            "{}-{}.tar",
            pkg.manifest().id,
            pkg.manifest().version
        ))
    });
    archive::write(&pkg, &output)?;
    println!("packaged {}", output.display());
    Ok(())
}

fn test(source: &Source) -> Result<()> {
    if source.path.is_dir() {
        let pkg = Package::load(&source.path)?;
        return runtime::test(&pkg, runtime::candidate(&pkg, &source.dependencies)?);
    }
    let temp = tempfile::tempdir()?;
    let installed = archive::unpack(&source.path, &temp.path().join("package"))?;
    runtime::test(
        &installed,
        runtime::candidate(&installed, &source.dependencies)?,
    )
}

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Action::New { directory } => new(&directory),
        Action::Package { source, output } => package(&source, output),
        Action::Test(source) => test(&source),
        Action::Build {
            directory,
            world,
            manifest_path,
        } => build::build(&directory, world, &manifest_path),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("noumena-mod: {e}");
            ExitCode::FAILURE
        }
    }
}
