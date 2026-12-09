//! `noumena-server`: runs the simulation headless, prints `tick=<n> hash=<hex>` on exit,
//! and stops cleanly on SIGTERM or SIGINT.

#[path = "console/mod.rs"]
mod console;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use clap::{Parser, Subcommand};
use noumena_core::DEFAULT_TICKS_PER_SECOND;
use noumena_server::health::{probe_health, spawn_health_server};
use noumena_server::{
    ServerConfig, add_tick_mirror, build_configured_server_app, frame_duration,
    run_until_exit_or_error, save_world, status,
};
use noumena_sim::{SimSpeed, TickPacing};
use noumena_world::WorldConfig;

#[derive(Parser)]
#[command(name = "noumena-server", version, about = "Noumena dedicated server")]
struct Cli {
    /// An external mod package directory. Repeat for each package.
    #[arg(long = "mod", value_name = "DIRECTORY")]
    mod_paths: Vec<PathBuf>,
    /// Read development commands from standard input (reload).
    #[arg(long)]
    dev_console: bool,
    #[command(subcommand)]
    command: Option<Command>,
    /// World seed.
    #[arg(long, env = "NOUMENA_SEED", default_value_t = 0)]
    seed: u64,
    /// Stop after this many ticks. Runs until stopped when omitted.
    #[arg(long, env = "NOUMENA_TICKS")]
    ticks: Option<u64>,
    /// Simulation ticks per second.
    #[arg(long, env = "NOUMENA_TPS", default_value_t = DEFAULT_TICKS_PER_SECOND,
          value_parser = clap::value_parser!(u32).range(1..=10_000))]
    tps: u32,
    /// Run ticks as fast as possible instead of at --tps.
    #[arg(long)]
    unlimited: bool,
    /// World height in levels: a multiple of 16. Sea level stays at five eighths of it.
    #[arg(long, default_value_t = 64)]
    levels: u32,
    /// Simulation speed: paused, 1, 2 or 3 (times --tps).
    #[arg(long)]
    speed: Option<SimSpeed>,
    /// Load a saved world before starting the simulation.
    #[arg(long)]
    load: Option<PathBuf>,
    /// Save the world after the simulation stops.
    #[arg(long)]
    save_on_exit: Option<PathBuf>,
    /// Developer tool: open a 3 × 3 shaft at x,y,z and one level down.
    #[cfg(feature = "dev")]
    #[arg(long, value_parser = parse_breach)]
    breach: Option<bevy_math::IVec3>,
    /// Serve the health endpoint on this address.
    #[arg(long, env = "NOUMENA_HEALTH_ADDR")]
    health_addr: Option<SocketAddr>,
    /// Listen for multiplayer clients on this TCP address (e.g. 0.0.0.0:7777).
    #[arg(long, env = "NOUMENA_LISTEN_ADDR")]
    listen: Option<SocketAddr>,
    /// Share one cooperative colony faction across all connected players.
    #[arg(long, env = "NOUMENA_COOP", default_value_t = false)]
    coop: bool,
    /// Maximum concurrent multiplayer clients.
    #[arg(long, env = "NOUMENA_MAX_PLAYERS", default_value_t = 8)]
    max_players: usize,
    /// Source-code URL advertised to clients during handshake (AGPL §13).
    #[arg(long, env = "NOUMENA_SOURCE_URL", default_value = noumena_net::DEFAULT_SOURCE_URL)]
    source_url: String,
}

#[derive(Subcommand)]
enum Command {
    /// Check a running server's health endpoint; exits 0 when healthy.
    Healthcheck {
        #[arg(long, default_value = "127.0.0.1:8080")]
        addr: SocketAddr,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if let Some(Command::Healthcheck { addr }) = cli.command {
        return healthcheck(addr);
    }
    let pacing = if cli.unlimited {
        TickPacing::Unlimited
    } else {
        TickPacing::Fixed {
            ticks_per_second: cli.tps,
        }
    };
    let mod_paths_for_net = cli.mod_paths.clone();
    let config = ServerConfig {
        seed: cli.seed,
        mod_paths: cli.mod_paths,
        startup_save: cli.load,
        pacing,
        max_ticks: cli.ticks,
        world: WorldConfig::with_levels(cli.levels),
        speed: cli.speed.unwrap_or_default(),
        allow_debug_commands: false,
    };
    if let Err(e) = config.world.validate() {
        eprintln!("noumena-server: invalid --levels {}: {e}", cli.levels);
        return ExitCode::from(2);
    }
    let stop = Arc::new(AtomicBool::new(false));
    let handler_stop = Arc::clone(&stop);
    if let Err(e) = ctrlc::set_handler(move || handler_stop.store(true, Ordering::Relaxed)) {
        eprintln!("noumena-server: cannot install signal handler: {e}");
        return ExitCode::from(2);
    }
    let mut app = match build_configured_server_app(&config) {
        Ok(app) => app,
        Err(error) => {
            eprintln!("noumena-server: {error}");
            return ExitCode::from(2);
        }
    };
    if let Some(speed) = cli.speed {
        app.insert_resource(speed);
    }
    if cli.dev_console
        && let Err(error) = console::install(&mut app)
    {
        eprintln!("noumena-server: {error}");
        return ExitCode::from(2);
    }
    #[cfg(feature = "dev")]
    if let Some(pos) = cli.breach
        && let Err(error) = noumena_server::debug_breach(app.world_mut(), pos)
    {
        eprintln!("noumena-server: {error}");
        return ExitCode::from(2);
    }
    let ticks = add_tick_mirror(&mut app);
    if let Some(addr) = cli.health_addr {
        match spawn_health_server(addr, ticks) {
            Ok(bound) => eprintln!("health listening on {bound}"),
            Err(e) => {
                eprintln!("noumena-server: cannot serve health on {addr}: {e}");
                return ExitCode::from(2);
            }
        }
    }
    if let Some(addr) = cli.listen {
        match noumena_server::attach_cli_multiplayer(
            &mut app,
            addr,
            cli.max_players,
            cli.coop,
            cli.source_url,
            &mod_paths_for_net,
        ) {
            Ok(bound) => eprintln!("multiplayer listening on {bound}"),
            Err(e) => {
                eprintln!("noumena-server: {e}");
                return ExitCode::from(2);
            }
        }
    }
    if run_until_exit_or_error(&mut app, frame_duration(pacing), &stop).is_error() {
        if let Some(error) = noumena_sim::simulation_error(app.world()) {
            eprintln!("noumena-server: {error}");
        }
        return ExitCode::FAILURE;
    }
    let view = noumena_server::camera_tile(app.world());
    if let Some(path) = cli.save_on_exit
        && let Err(error) = save_world(app.world_mut(), &path, view)
    {
        eprintln!("noumena-server: cannot save {}: {error}", path.display());
        return ExitCode::from(2);
    }
    match status(&mut app) {
        Ok(status) => println!("{status}"),
        Err(error) => {
            eprintln!("noumena-server: {error}");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

fn healthcheck(addr: SocketAddr) -> ExitCode {
    match probe_health(addr, Duration::from_secs(3)) {
        Ok(tick) => {
            println!("ok tick={tick}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(1)
        }
    }
}

#[cfg(feature = "dev")]
fn parse_breach(input: &str) -> Result<bevy_math::IVec3, String> {
    let why = "a breach must have integer coordinates x,y,z";
    let values = input
        .split(',')
        .map(str::parse)
        .collect::<Result<Vec<i32>, _>>()
        .map_err(|_| why.to_owned())?;
    let coords: [i32; 3] = values.try_into().map_err(|_| why.to_owned())?;
    Ok(bevy_math::IVec3::from_array(coords))
}
