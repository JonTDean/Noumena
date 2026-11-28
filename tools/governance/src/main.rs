//! `noumena-governance`: checks every workspace package's Rust source trees against the
//! structural limits. Exits 0 when compliant, 1 on violations and 2 on errors.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;
use noumena_governance::tree::{Limits, check_roots, discover_roots};

#[derive(Parser)]
#[command(about = "Check Noumena's source trees against the structural limits")]
struct Cli {
    /// Workspace root. Defaults to the workspace this tool was built from, so the result
    /// does not depend on the current directory.
    #[arg(long)]
    workspace: Option<PathBuf>,
}

fn default_workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let requested = cli.workspace.unwrap_or_else(default_workspace);
    let workspace = match requested.canonicalize() {
        Ok(path) => path,
        Err(e) => {
            eprintln!(
                "governance: cannot open workspace {}: {e}",
                requested.display()
            );
            return ExitCode::from(2);
        }
    };
    let result = discover_roots(&workspace)
        .and_then(|roots| check_roots(&roots, &Limits::default()).map(|v| (roots.len(), v)));
    match result {
        Err(e) => {
            eprintln!("governance: {e}");
            ExitCode::from(2)
        }
        Ok((roots, violations)) if violations.is_empty() => {
            println!("governance: ok ({roots} roots)");
            ExitCode::SUCCESS
        }
        Ok((roots, violations)) => {
            for mut v in violations.iter().cloned() {
                if let Ok(rel) = v.path.strip_prefix(&workspace) {
                    v.path = rel.to_path_buf();
                }
                println!("{v}");
            }
            println!(
                "governance: {} violation(s) in {roots} roots",
                violations.len()
            );
            ExitCode::from(1)
        }
    }
}
