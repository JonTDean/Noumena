//! `noumena-client`: opens the game window and runs a local server in-process.

use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;
use noumena_client::menu::actions::seed_from_text;
use noumena_client::{WindowedOptions, build_windowed_app};
use noumena_server::ServerConfig;

#[derive(Parser)]
#[command(name = "noumena-client", version, about = "Noumena")]
struct Cli {
    /// Numeric world seed or text to hash into a seed.
    #[arg(long)]
    seed: Option<String>,
    /// Developer tool: open a 3 × 3 shaft at x,y,z and one level down.
    #[cfg(feature = "dev")]
    #[arg(long, value_parser = parse_breach, value_name = "X,Y,Z")]
    breach: Option<bevy::math::IVec3>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let seed = match cli.seed {
        Some(seed) => seed_from_text(&seed),
        None => SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs()),
    };
    let options = WindowedOptions {
        #[cfg(feature = "dev")]
        breach: cli.breach,
    };
    let server = ServerConfig {
        seed,
        ..ServerConfig::default()
    };
    let result = build_windowed_app(server, options).run();
    match result {
        bevy::app::AppExit::Success => ExitCode::SUCCESS,
        bevy::app::AppExit::Error(code) => ExitCode::from(code.get()),
    }
}

#[cfg(feature = "dev")]
fn parse_breach(input: &str) -> Result<bevy::math::IVec3, String> {
    let invalid = || "a breach must have integer coordinates x,y,z".to_owned();
    let values = input
        .split(',')
        .map(str::parse)
        .collect::<Result<Vec<i32>, _>>()
        .map_err(|_| invalid())?;
    let coords: [i32; 3] = values.try_into().map_err(|_| invalid())?;
    Ok(bevy::math::IVec3::from_array(coords))
}
