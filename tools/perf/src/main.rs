//! `noumena-perf run`: runs every scenario, writes the results as JSON, and optionally
//! checks them against a version's budgets and a previous run. Exits 1 on any failure.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use noumena_perf::budget::{Budgets, regressions};
use noumena_perf::scenario::{PerfResult, SCENARIOS, run};

/// Allowed slowdown against the baseline before it counts as a regression.
const REGRESSION_TOLERANCE: f64 = 0.10;

#[derive(Parser)]
#[command(name = "noumena-perf", about = "Run Noumena's performance scenarios")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Time one fresh paired-world sample; see the mod spike driver for repeated acceptance.
    ModSpike {
        #[arg(long)]
        fixtures: PathBuf,
        #[arg(long)]
        backend: String,
        #[arg(long)]
        mods: bool,
        #[arg(long)]
        observe: bool,
        #[arg(long)]
        out: PathBuf,
    },
    Run {
        /// Where to write the results JSON.
        #[arg(long)]
        out: PathBuf,
        /// Budgets file to check against (requires --version).
        #[arg(long, requires = "version")]
        check: Option<PathBuf>,
        /// Roadmap version whose budgets apply, e.g. 0.0.
        #[arg(long)]
        version: Option<String>,
        /// A previous results JSON to compare against.
        #[arg(long)]
        baseline: Option<PathBuf>,
        /// Run only these named headless scenarios (repeatable); defaults to all.
        #[arg(long = "scenario")]
        scenarios: Vec<String>,
        /// Append actual measurements from another run, such as the graphical client.
        #[arg(long = "include")]
        include: Vec<PathBuf>,
    },
}

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Command::ModSpike {
            fixtures,
            backend,
            mods,
            observe,
            out,
        } => noumena_perf::spike::run(&fixtures, &backend, mods, observe).and_then(|row| {
            std::fs::write(out, serde_json::to_vec(&row)?)?;
            Ok(true)
        }),
        Command::Run {
            out,
            check,
            version,
            baseline,
            scenarios,
            include,
        } => execute(
            &out,
            check,
            version.as_deref(),
            baseline,
            &scenarios,
            &include,
        ),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("noumena-perf: {e}");
            ExitCode::from(2)
        }
    }
}

fn execute(
    out: &std::path::Path,
    check: Option<PathBuf>,
    version: Option<&str>,
    baseline: Option<PathBuf>,
    scenarios: &[String],
    include: &[PathBuf],
) -> Result<bool, Box<dyn std::error::Error>> {
    for name in scenarios {
        if !SCENARIOS.iter().any(|s| s.name == name) {
            return Err(format!("unknown scenario {name:?}").into());
        }
    }
    let mut results: Vec<PerfResult> = SCENARIOS
        .iter()
        .filter(|s| scenarios.is_empty() || scenarios.iter().any(|name| name == s.name))
        .map(|s| {
            run(
                s,
                if matches!(
                    s.name,
                    "ecology-soak"
                        | "animals-10k"
                        | "plants-50k"
                        | "ecology-combined"
                        | "ecology-limits"
                ) {
                    0
                } else {
                    42
                },
            )
        })
        .collect::<Result<_, _>>()?;
    for path in include {
        let measured: Vec<PerfResult> = serde_json::from_slice(&std::fs::read(path)?)?;
        results.extend(measured);
    }
    for r in &results {
        println!(
            "{}: {:.0} ticks/s ({} ticks in {:.1} ms)",
            r.scenario, r.ticks_per_second, r.ticks, r.elapsed_ms
        );
    }
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(out, serde_json::to_string_pretty(&results)?)?;
    let mut ok = true;
    if let (Some(path), Some(version)) = (check, version) {
        for failure in Budgets::load(&path)?.check(version, &results)? {
            println!("budget: {failure}");
            ok = false;
        }
    }
    if let Some(path) = baseline {
        let previous: Vec<PerfResult> = serde_json::from_str(&std::fs::read_to_string(path)?)?;
        for regression in regressions(&previous, &results, REGRESSION_TOLERANCE) {
            println!("regression: {regression}");
            ok = false;
        }
    }
    println!("perf: {}", if ok { "ok" } else { "FAILED" });
    Ok(ok)
}
