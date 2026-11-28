//! The structural limits and the violations reported against them.

use std::fmt;
use std::ops::RangeInclusive;
use std::path::PathBuf;

/// The structural limits, all inclusive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limits {
    pub max_child_dirs: usize,
    pub min_files: usize,
    pub max_files: usize,
    pub max_sloc: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_child_dirs: 3,
            min_files: 1,
            max_files: 4,
            max_sloc: 200,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ViolationKind {
    TooManyChildDirs,
    TooFewFiles,
    TooManyFiles,
    TooManySloc,
}

impl fmt::Display for ViolationKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TooManyChildDirs => "too many child directories",
            Self::TooFewFiles => "too few source files",
            Self::TooManyFiles => "too many source files",
            Self::TooManySloc => "too many source lines",
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Violation {
    pub path: PathBuf,
    pub kind: ViolationKind,
    pub measured: usize,
    pub allowed: RangeInclusive<usize>,
}

impl Ord for Violation {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (&self.path, self.kind).cmp(&(&other.path, other.kind))
    }
}

impl PartialOrd for Violation {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (lo, hi) = (self.allowed.start(), self.allowed.end());
        let (path, kind, measured) = (self.path.display(), self.kind, self.measured);
        write!(f, "{path}: {kind}: {measured} (allowed {lo}..={hi})")
    }
}
