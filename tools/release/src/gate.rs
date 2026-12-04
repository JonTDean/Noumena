//! The release gate: a tag `vX.Y.Z` needs `docs/versions/vX.Y.md`, and a release that is
//! not a pre-release also needs every box in that doc's exit checklist ticked.

use std::fmt;
use std::path::{Path, PathBuf};

use semver::Version;

/// The sections every version doc (and the template) must have, in order.
pub const REQUIRED_HEADINGS: &[&str] = &[
    "## Status",
    "## Theme",
    "## In scope",
    "## Out of scope",
    "## Deliverables",
    "## Acceptance criteria",
    "## Performance budgets",
    "## Version changes",
    "## New crates",
    "## Risks and open questions",
    "## Exit checklist",
];

const CHECKLIST_HEADING: &str = "## Exit checklist";

#[derive(Debug)]
pub enum GateError {
    MissingDoc(PathBuf),
    MissingChecklist(PathBuf),
    Unchecked { doc: PathBuf, items: Vec<String> },
    VersionMismatch { tag: Version, workspace: String },
    Manifest(String),
}

impl fmt::Display for GateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingDoc(p) => write!(f, "version doc {} does not exist", p.display()),
            Self::MissingChecklist(p) => {
                write!(f, "{} has no \"{CHECKLIST_HEADING}\" section", p.display())
            }
            Self::Unchecked { doc, items } => {
                writeln!(f, "{} has unticked exit-checklist items:", doc.display())?;
                items.iter().try_for_each(|item| writeln!(f, "  {item}"))
            }
            Self::VersionMismatch { tag, workspace } => {
                write!(
                    f,
                    "tag v{tag} does not match the workspace version {workspace:?}"
                )
            }
            Self::Manifest(e) => write!(f, "Cargo.toml: {e}"),
        }
    }
}

impl std::error::Error for GateError {}

/// The required headings missing from a version doc.
#[must_use]
pub fn lint_version_doc(text: &str) -> Vec<&'static str> {
    REQUIRED_HEADINGS
        .iter()
        .copied()
        .filter(|heading| !text.lines().any(|line| line.trim_end() == *heading))
        .collect()
}

/// The doc that governs `version`: `vMAJOR.MINOR.md` in `versions_dir`.
#[must_use]
pub fn doc_path(version: &Version, versions_dir: &Path) -> PathBuf {
    versions_dir.join(format!("v{}.{}.md", version.major, version.minor))
}

/// A tag must name the version the workspace was released as, so the published binaries
/// report the version they were tagged with.
pub fn check_workspace_version(version: &Version, cargo_toml: &str) -> Result<(), GateError> {
    let doc: toml_edit::DocumentMut = cargo_toml
        .parse()
        .map_err(|e| GateError::Manifest(format!("{e}")))?;
    let workspace = doc
        .get("workspace")
        .and_then(|w| w.get("package"))
        .and_then(|p| p.get("version"))
        .and_then(|v| v.as_str())
        .ok_or_else(|| GateError::Manifest("no [workspace.package] version".into()))?;
    if workspace == version.to_string() {
        Ok(())
    } else {
        Err(GateError::VersionMismatch {
            tag: version.clone(),
            workspace: workspace.to_owned(),
        })
    }
}

/// Checks whether `version` may be tagged.
pub fn check_release(version: &Version, versions_dir: &Path) -> Result<(), GateError> {
    let doc = doc_path(version, versions_dir);
    let Ok(text) = std::fs::read_to_string(&doc) else {
        return Err(GateError::MissingDoc(doc));
    };
    check_release_text(version, doc, &text)
}

pub(crate) fn check_release_text(
    version: &Version,
    doc: PathBuf,
    text: &str,
) -> Result<(), GateError> {
    if !version.pre.is_empty() {
        return Ok(());
    }
    let mut lines = text
        .lines()
        .skip_while(|line| line.trim_end() != CHECKLIST_HEADING);
    if lines.next().is_none() {
        return Err(GateError::MissingChecklist(doc));
    }
    let items: Vec<String> = lines
        .take_while(|line| !line.starts_with("## "))
        .map(str::trim)
        .filter(|line| line.starts_with("- [ ]"))
        .map(str::to_owned)
        .collect();
    if items.is_empty() {
        Ok(())
    } else {
        Err(GateError::Unchecked { doc, items })
    }
}
