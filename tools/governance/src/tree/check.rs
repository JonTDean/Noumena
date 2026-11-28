//! Walking governed roots and checking directory and file limits.
//!
//! A directory is governed when its subtree contains at least one `.rs` file. Data-only
//! directories are outside the boundary and are neither checked nor counted as children.

use std::fs;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};

use super::{GovernanceError, Limits, Violation, ViolationKind};
use crate::sloc::count_sloc;

fn io_err(path: &Path) -> impl FnOnce(std::io::Error) -> GovernanceError + '_ {
    move |source| GovernanceError::Io {
        path: path.to_path_buf(),
        source,
    }
}

/// Checks every root and returns all violations, sorted by path and then kind.
pub fn check_roots(roots: &[PathBuf], limits: &Limits) -> Result<Vec<Violation>, GovernanceError> {
    let mut violations = Vec::new();
    for root in roots {
        if !root.is_dir() {
            return Err(GovernanceError::MissingRoot(root.clone()));
        }
        visit(root, limits, &mut violations)?;
    }
    violations.sort();
    Ok(violations)
}

/// Checks `dir` and its subtree; returns whether `dir` is governed.
fn visit(dir: &Path, limits: &Limits, out: &mut Vec<Violation>) -> Result<bool, GovernanceError> {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(io_err(dir))?
        .map(|e| e.map(|e| e.path()).map_err(io_err(dir)))
        .collect::<Result<_, _>>()?;
    entries.sort();
    let mut files = 0;
    let mut governed_children = 0;
    for path in &entries {
        if path.is_dir() {
            governed_children += usize::from(visit(path, limits, out)?);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            files += 1;
            let source = fs::read_to_string(path).map_err(io_err(path))?;
            let sloc = count_sloc(&source);
            if sloc > limits.max_sloc {
                out.push(violation(
                    path,
                    ViolationKind::TooManySloc,
                    sloc,
                    0..=limits.max_sloc,
                ));
            }
        }
    }
    if files == 0 && governed_children == 0 {
        return Ok(false);
    }
    if governed_children > limits.max_child_dirs {
        let allowed = 0..=limits.max_child_dirs;
        out.push(violation(
            dir,
            ViolationKind::TooManyChildDirs,
            governed_children,
            allowed,
        ));
    }
    let allowed = limits.min_files..=limits.max_files;
    if files < limits.min_files {
        out.push(violation(dir, ViolationKind::TooFewFiles, files, allowed));
    } else if files > limits.max_files {
        out.push(violation(dir, ViolationKind::TooManyFiles, files, allowed));
    }
    Ok(true)
}

fn violation(
    path: &Path,
    kind: ViolationKind,
    measured: usize,
    allowed: RangeInclusive<usize>,
) -> Violation {
    Violation {
        path: path.to_path_buf(),
        kind,
        measured,
        allowed,
    }
}
