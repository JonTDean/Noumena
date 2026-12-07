//! `noumena-client`: opens the game window and runs a local server in-process.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use clap::Parser;
use noumena_client::camera::ViewBenchmark;
use noumena_client::menu::actions::seed_from_text;
use noumena_client::{RemoteSession, WindowedOptions, build_windowed_app};
use noumena_server::ServerConfig;

#[derive(Parser)]
#[command(name = "noumena-client", version, about = "Noumena")]
struct Cli {
    /// An external mod package directory. Repeat for each package.
    #[arg(long = "mod", value_name = "DIRECTORY")]
    mod_paths: Vec<PathBuf>,
    /// Load this save using the selected packages.
    #[arg(long)]
    load: Option<PathBuf>,
    /// Numeric world seed or text to hash into a seed.
    #[arg(long)]
    seed: Option<String>,
    /// Measure the steady default view at 1920×1080 for this many seconds.
    #[arg(long, value_parser = clap::value_parser!(u64).range(1..), value_name = "SECONDS")]
    bench_view: Option<u64>,
    /// Write benchmark JSON to this file. Defaults to standard output.
    #[arg(long, requires = "bench_view", value_name = "PATH")]
    bench_out: Option<PathBuf>,
    /// Save a screenshot of the warmed benchmark view before measuring.
    #[arg(long, requires = "bench_view", value_name = "PNG")]
    bench_screenshot: Option<PathBuf>,
    /// Connect to a remote v0.6 multiplayer server at host:port.
    #[arg(long, value_name = "ADDR")]
    connect: Option<SocketAddr>,
    /// Player name advertised during multiplayer handshake.
    #[arg(long, default_value = "Founder")]
    player: String,
    /// Developer tool: open a 3 × 3 shaft at x,y,z and one level down.
    #[cfg(feature = "dev")]
    #[arg(long, value_parser = parse_breach, conflicts_with = "bench_view", value_name = "X,Y,Z")]
    breach: Option<bevy::math::IVec3>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if cli.bench_out.is_some() && cli.bench_out == cli.bench_screenshot {
        eprintln!("noumena-client: the benchmark result and screenshot need different paths.");
        return ExitCode::FAILURE;
    }
    let smart_bypass = cli.load.is_some()
        || cli.seed.is_some()
        || cli.bench_view.is_some()
        || cli.connect.is_some();
    let seed = match cli.seed {
        Some(seed) => seed_from_text(&seed),
        None if cli.bench_view.is_some() => seed_from_text("noumena"),
        None => {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos() as u64);
            let entropy = format!("{now}:{}", std::process::id());
            seed_from_text(&entropy)
        }
    };
    let options = WindowedOptions {
        benchmark: cli.bench_view.map(|seconds| ViewBenchmark {
            duration: Duration::from_secs(seconds),
            output: cli.bench_out,
            screenshot: cli.bench_screenshot,
        }),
        start_on_title: !smart_bypass,
        #[cfg(feature = "dev")]
        breach: cli.breach,
    };
    let server = ServerConfig {
        mod_paths: cli.mod_paths,
        startup_save: cli.load,
        seed,
        allow_debug_commands: true,
        ..ServerConfig::default()
    };
    let mut app = build_windowed_app(server, options);
    if let Some(addr) = cli.connect {
        let mut remote = RemoteSession::default();
        if let Err(err) = remote.connect(addr, cli.player, None) {
            eprintln!("noumena-client: {err}");
            return ExitCode::FAILURE;
        }
        app.insert_resource(remote);
    }
    let result = app.run();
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
