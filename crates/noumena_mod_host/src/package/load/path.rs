use super::PackageError;
use std::{
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
};

pub(super) struct PackageRoot {
    path: PathBuf,
    #[cfg(unix)]
    directory: File,
    #[cfg(windows)]
    _directory: File,
}

impl PackageRoot {
    pub(super) fn open(path: &Path) -> Result<Self, PackageError> {
        let normalized: PathBuf = path.components().collect();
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
        if relative
            .split('/')
            .any(|part| matches!(part, "" | "." | "..") || part.contains(['\\', ':', '\0']))
        {
            return Err(PackageError::Path(relative.to_owned()));
        }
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

fn is_link(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        return metadata.file_attributes() & 0x400 != 0; // FILE_ATTRIBUTE_REPARSE_POINT
    }
    #[cfg(not(windows))]
    metadata.is_symlink()
}

fn path_error(path: &Path) -> PackageError {
    PackageError::Path(path.display().to_string())
}

fn io_error(path: &Path, source: std::io::Error) -> PackageError {
    PackageError::Io {
        path: path.into(),
        source,
    }
}

#[cfg(unix)]
fn unix_error(path: &Path, error: rustix::io::Errno) -> PackageError {
    match error {
        rustix::io::Errno::LOOP | rustix::io::Errno::NOTDIR => path_error(path),
        _ => io_error(path, error.into()),
    }
}

#[cfg(unix)]
fn open_directory(path: &Path) -> Result<File, PackageError> {
    use rustix::fs::{Mode, OFlags, open, openat};
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let mut fd = open("/", flags, Mode::empty()).map_err(|e| unix_error(path, e))?;
    for part in path.components().skip(1) {
        fd =
            openat(&fd, part.as_os_str(), flags, Mode::empty()).map_err(|e| unix_error(path, e))?;
    }
    Ok(fd.into())
}

#[cfg(windows)]
fn windows_open(path: &Path, directory: bool) -> Result<File, PackageError> {
    use std::os::windows::fs::OpenOptionsExt;
    const SHARE_READ: u32 = 1;
    const OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    const BACKUP_SEMANTICS: u32 = 0x0200_0000;
    let flags = OPEN_REPARSE_POINT | if directory { BACKUP_SEMANTICS } else { 0 };
    let file = fs::OpenOptions::new()
        .read(true)
        .share_mode(SHARE_READ)
        .custom_flags(flags)
        .open(path)
        .map_err(|source| io_error(path, source))?;
    let metadata = file.metadata().map_err(|source| io_error(path, source))?;
    if is_link(&metadata) || directory != metadata.is_dir() {
        return Err(path_error(path));
    }
    Ok(file)
}
