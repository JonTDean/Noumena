use super::PackageError;
use std::{
    fs::{self, File},
    io,
    path::Path,
};

pub(super) fn is_link(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        return metadata.file_attributes() & 0x400 != 0; // FILE_ATTRIBUTE_REPARSE_POINT
    }
    #[cfg(not(windows))]
    metadata.is_symlink()
}

pub(super) fn path_error(path: &Path) -> PackageError {
    PackageError::Path(path.display().to_string())
}

pub(super) fn io_error(path: &Path, source: io::Error) -> PackageError {
    PackageError::Io {
        path: path.into(),
        source,
    }
}

#[cfg(unix)]
pub(super) fn unix_error(path: &Path, error: rustix::io::Errno) -> PackageError {
    match error {
        rustix::io::Errno::LOOP | rustix::io::Errno::NOTDIR => path_error(path),
        _ => io_error(path, error.into()),
    }
}

#[cfg(unix)]
pub(super) fn open_directory(path: &Path) -> Result<File, PackageError> {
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
pub(super) fn windows_open(path: &Path, directory: bool) -> Result<File, PackageError> {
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
