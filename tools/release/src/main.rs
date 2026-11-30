//! `noumena-release`: the release gate, version-doc linting, and release preparation.
//! Paths resolve against the workspace this tool was built from, not the current directory.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use noumena_release::{gate, prepare, tag};
use semver::Version;

#[derive(Parser)]
#[command(name = "noumena-release", about = "Noumena release tooling")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check whether a version may be tagged (exit 0) or not (exit 1).
    Gate { version: Version },
    /// Check that every version doc in a directory has the template's sections.
    LintDocs { dir: PathBuf },
    /// Bump the version, regenerate the changelog, commit and tag. Never pushes.
    Prepare {
        version: Version,
        /// Create a release commit for review without tagging it.
        #[arg(long)]
        no_tag: bool,
    },
    /// Tag a clean, reviewed main commit after fetching the selected remote.
    Tag {
        version: Version,
        #[arg(long, default_value = "gitea")]
        remote: String,
    },
}

fn workspace_root() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    root.canonicalize().unwrap_or(root)
}

fn main() -> ExitCode {
    let root = workspace_root();
    let result = match Cli::parse().command {
        Command::Gate { version } => std::fs::read_to_string(root.join("Cargo.toml"))
            .map_err(|e| e.to_string())
            .and_then(|manifest| {
                gate::check_workspace_version(&version, &manifest)
                    .and_then(|()| gate::check_release(&version, &root.join("docs/versions")))
                    .map_err(|e| e.to_string())
            })
            .map(|()| println!("gate: v{version} may be tagged")),
        Command::LintDocs { dir } => lint_docs(&root.join(dir)),
        Command::Prepare { version, no_tag } => if no_tag {
            prepare::run_no_tag(&root, &version)
        } else {
            prepare::run(&root, &version)
        }
        .map_err(|e| e.to_string()),
        Command::Tag { version, remote } => {
            tag::run(&root, &version, &remote).map_err(|e| e.to_string())
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("noumena-release: {message}");
            ExitCode::from(1)
        }
    }
}

fn lint_docs(dir: &Path) -> Result<(), String> {
    let entries =
        std::fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
    let mut docs: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|ext| ext == "md"))
        .collect();
    docs.sort();
    if docs.is_empty() {
        return Err(format!("no version docs in {}", dir.display()));
    }
    let mut problems = Vec::new();
    for doc in &docs {
        let text = std::fs::read_to_string(doc).map_err(|e| e.to_string())?;
        for heading in gate::lint_version_doc(&text) {
            problems.push(format!("{}: missing \"{heading}\"", doc.display()));
        }
    }
    if problems.is_empty() {
        println!("docs-check: ok ({} docs)", docs.len());
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}
