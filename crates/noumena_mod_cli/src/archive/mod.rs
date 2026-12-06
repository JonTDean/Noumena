//! Deterministic file-only tar archives. Decode and admit the complete package before extraction.
use crate::Result;
use noumena_mod_host::package::{MAX_FILES, MAX_PACKAGE_BYTES, Package};
use std::{
    borrow::Cow,
    fs::{self, File},
    io::{Read, Write},
    path::Path,
};

pub fn write(package: &Package, output: &Path) -> Result<()> {
    extraction_paths(package.files().map(|(path, _)| path))?;
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    let mut archive = tar::Builder::new(temp.as_file_mut());
    for (name, bytes) in package.files() {
        let mut header = tar::Header::new_gnu();
        header.set_size(bytes.len() as u64);
        header.set_mode(0o644);
        header.set_uid(0);
        header.set_gid(0);
        header.set_mtime(0);
        archive.append_data(&mut header, name, bytes)?;
    }
    archive.into_inner()?;
    temp.persist_noclobber(output)?;
    Ok(())
}

// Windows supports paths up to 32767 UTF-16 units. Bound long-name metadata independently
// of the package data limit, including when parsing an archive produced on another platform.
const MAX_NAME_BYTES: usize = 4 * 32767;
const MAX_ARCHIVE_BYTES: usize = MAX_PACKAGE_BYTES + MAX_FILES * (MAX_NAME_BYTES + 2048) + 1024;

fn read(path: &Path) -> Result<Package> {
    #[cfg(unix)]
    let file = {
        use rustix::fs::{Mode, OFlags, open};
        File::from(open(
            path,
            OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC,
            Mode::empty(),
        )?)
    };
    #[cfg(not(unix))]
    let file = File::open(path)?;
    let meta = file.metadata()?;
    if !meta.is_file() || meta.len() > MAX_ARCHIVE_BYTES as u64 {
        return Err("invalid mod archive size or file type".into());
    }
    let mut archive = tar::Archive::new(file.take(MAX_ARCHIVE_BYTES as u64 + 1));
    archive.set_ignore_zeros(true);
    let mut files = Vec::new();
    let mut long_name = None;
    let mut remaining = MAX_PACKAGE_BYTES as u64;
    for entry in archive.entries()?.raw(true) {
        let mut entry = entry?;
        let kind = entry.header().entry_type();
        if kind.is_gnu_longname() {
            if long_name.is_some() || entry.size() > MAX_NAME_BYTES as u64 + 1 {
                return Err("invalid long-name header".into());
            }
            let mut name = Vec::new();
            entry.read_to_end(&mut name)?;
            if name.pop() != Some(0) {
                return Err("unterminated long name".into());
            }
            long_name = Some(String::from_utf8(name)?);
            continue;
        }
        if !kind.is_file() || files.len() >= MAX_FILES || entry.size() > remaining {
            return Err("invalid mod archive file type, count or size".into());
        }
        let name = match long_name.take() {
            Some(name) => name,
            None => String::from_utf8(entry.path_bytes().into_owned())?,
        };
        remaining -= entry.size();
        let mut bytes = vec![0; entry.size() as usize];
        entry.read_exact(&mut bytes)?;
        files.push((name, bytes));
    }
    if long_name.is_some() {
        return Err("long name without file".into());
    }
    let refs: Vec<_> = files
        .iter()
        .map(|(n, b)| (n.as_str(), b.as_slice()))
        .collect();
    let package = Package::from_embedded(&refs)?;
    extraction_paths(package.files().map(|(path, _)| path))?;
    Ok(package)
}

// Sorting by components places a file immediately before its first descendant.
// Each complete normalized name is indexed once regardless of its nesting depth.
fn archive_paths<'a>(paths: impl Iterator<Item = &'a str>) -> Result<Vec<Cow<'a, str>>> {
    let mut names = Vec::new();
    for path in paths {
        if path.len() > MAX_NAME_BYTES {
            return Err("archive name exceeds the maximum length".into());
        }
        #[cfg(windows)]
        if !path.split('/').all(windows_filename) {
            return Err(format!("invalid Windows archive path {path}").into());
        }
        names.push(if cfg!(any(windows, target_os = "macos")) {
            Cow::Owned(path.to_lowercase())
        } else {
            Cow::Borrowed(path)
        });
    }
    names.sort_unstable_by(|a, b| a.split('/').cmp(b.split('/')));
    Ok(names)
}

fn extraction_paths<'a>(paths: impl Iterator<Item = &'a str>) -> Result<()> {
    let names = archive_paths(paths)?;
    for pair in names.windows(2) {
        if let Some(suffix) = pair[1].strip_prefix(pair[0].as_ref())
            && (suffix.is_empty() || suffix.starts_with('/'))
        {
            return Err(format!("archive path collision {}", pair[0]).into());
        }
    }
    Ok(())
}

#[cfg(windows)]
fn windows_filename(part: &str) -> bool {
    let lower = part.to_lowercase();
    let device = lower.split('.').next().unwrap();
    let numbered = device
        .strip_prefix("com")
        .or_else(|| device.strip_prefix("lpt"));
    !part.ends_with(['.', ' '])
        && !part
            .chars()
            .any(|c| c.is_control() || "<>\"|?*".contains(c))
        && !matches!(device, "con" | "prn" | "aux" | "nul" | "conin$" | "conout$")
        && !numbered.is_some_and(|n| {
            matches!(n, "¹" | "²" | "³") || n.len() == 1 && n.as_bytes()[0].is_ascii_digit()
        })
}

/// Writes only previously validated regular file bytes beneath a new directory.
pub fn unpack(archive: &Path, directory: &Path) -> Result<Package> {
    let package = read(archive)?;
    let guard = crate::fresh_directory(directory)?;
    for (name, bytes) in package.files() {
        let path = directory.join(name);
        fs::create_dir_all(path.parent().unwrap())?;
        File::create_new(path)?.write_all(bytes)?;
    }
    let installed = Package::load(directory)?;
    if installed.fingerprint() != package.fingerprint() {
        return Err("extracted package identity changed".into());
    }
    let _ = guard.keep();
    Ok(installed)
}

#[cfg(test)]
mod tests;
