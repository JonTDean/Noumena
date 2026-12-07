#[cfg(windows)]
use super::platform::windows_open;
#[cfg(unix)]
use super::platform::{open_directory, unix_error};
use super::{
    PackageError,
    platform::{io_error, is_link, path_error},
};
use std::{
    fs::{self, File},
    io::Read,
    path::{Component, Path, PathBuf},
};

pub(super) fn relative_path(relative: &str) -> Result<(), PackageError> {
    if relative
        .split('/')
        .any(|part| matches!(part, "" | "." | "..") || part.contains(['\\', ':', '\0']))
    {
        return Err(PackageError::Path(relative.to_owned()));
    }
    Ok(())
}

pub(super) struct PackageRoot {
    path: PathBuf,
    #[cfg(unix)]
    directory: File,
    #[cfg(windows)]
    _directory: File,
}

impl PackageRoot {
    pub(super) fn open(path: &Path) -> Result<Self, PackageError> {
        let mut normalized = PathBuf::new();
        for part in path.components() {
            if part == Component::ParentDir
                && matches!(
                    normalized.components().next_back(),
                    Some(Component::Normal(_))
                )
            {
                let meta = fs::symlink_metadata(&normalized).map_err(|e| io_error(path, e))?;
                if !meta.is_dir() || is_link(&meta) {
                    return Err(path_error(path));
                }
                normalized.pop();
            } else {
                normalized.push(part);
            }
        }
        if matches!(
            normalized.components().next_back(),
            Some(Component::ParentDir)
        ) {
            return Err(path_error(path));
        }
        // Canonicalize ancestors while retaining the selected package root for a no-follow open.
        let canonical = |part: &Path| part.canonicalize().map_err(|source| io_error(path, source));
        let path = match normalized.parent().zip(normalized.file_name()) {
            Some((parent, name)) => {
                let parent = if parent.as_os_str().is_empty() {
                    Path::new(".")
                } else {
                    parent
                };
                canonical(parent)?.join(name)
            }
            None => canonical(&normalized)?,
        };
        #[cfg(unix)]
        let directory = open_directory(&path)?;
        #[cfg(windows)]
        let directory = windows_open(&path, true)?;
        #[cfg(not(any(unix, windows)))]
        {
            let metadata = fs::symlink_metadata(&path).map_err(|source| io_error(&path, source))?;
            if !metadata.is_dir() || is_link(&metadata) {
                return Err(path_error(&path));
            }
        }
        Ok(Self {
            path,
            #[cfg(unix)]
            directory,
            #[cfg(windows)]
            _directory: directory,
        })
    }

    pub(super) fn read(&self, relative: &str, limit: usize) -> Result<Vec<u8>, PackageError> {
        let path = self.path.join(relative);
        let file = self.open_file(relative)?;
        let metadata = file.metadata().map_err(|source| io_error(&path, source))?;
        if !metadata.is_file() || is_link(&metadata) {
            return Err(path_error(&path));
        }
        let size = metadata.len();
        let oversized = || PackageError::Limit(format!("bytes in {}", path.display()));
        if size > limit as u64 {
            return Err(oversized());
        }
        let mut bytes = Vec::with_capacity(size as usize);
        file.take(limit as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|source| io_error(&path, source))?;
        if bytes.len() > limit {
            return Err(oversized());
        }
        Ok(bytes)
    }

    #[cfg(unix)]
    fn open_file(&self, relative: &str) -> Result<File, PackageError> {
        use rustix::fs::{Mode, OFlags, openat};
        let mut parts = relative.split('/').peekable();
        let mut directory = None;
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK;
        while let Some(part) = parts.next() {
            let parent = directory.as_ref().unwrap_or(&self.directory);
            let is_directory = parts.peek().is_some();
            let flags = if is_directory {
                flags | OFlags::DIRECTORY
            } else {
                flags
            };
            let fd = openat(parent, part, flags, Mode::empty())
                .map_err(|e| unix_error(&self.path.join(relative), e))?;
            let file = File::from(fd);
            if !is_directory {
                return Ok(file);
            }
            directory = Some(file);
        }
        Err(PackageError::Path(relative.into()))
    }

    #[cfg(windows)]
    fn open_file(&self, relative: &str) -> Result<File, PackageError> {
        // Retain each parent handle without sharing writes or deletion during the descent.
        let mut handles = Vec::new();
        let mut candidate = self.path.clone();
        let mut parts = relative.split('/').peekable();
        while let Some(part) = parts.next() {
            candidate.push(part);
            if parts.peek().is_none() {
                return windows_open(&candidate, false);
            }
            handles.push(windows_open(&candidate, true)?);
        }
        Err(PackageError::Path(relative.into()))
    }

    #[cfg(not(any(unix, windows)))]
    fn open_file(&self, relative: &str) -> Result<File, PackageError> {
        let mut candidate = self.path.clone();
        for part in relative.split('/') {
            candidate.push(part);
            let metadata =
                fs::symlink_metadata(&candidate).map_err(|source| io_error(&candidate, source))?;
            if is_link(&metadata) {
                return Err(path_error(&candidate));
            }
        }
        if !candidate
            .canonicalize()
            .map_err(|source| io_error(&candidate, source))?
            .starts_with(&self.path)
        {
            return Err(path_error(&candidate));
        }
        File::open(&candidate).map_err(|source| io_error(&candidate, source))
    }
}
