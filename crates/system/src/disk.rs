use std::{io, path::Path};

pub fn available_bytes(path: &Path) -> io::Result<u64> {
    volume_capacity(path).map(|(_, available)| available)
}

/// Total and available bytes on the volume containing this directory.
#[cfg(unix)]
pub fn volume_capacity(path: &Path) -> io::Result<(u64, u64)> {
    let stat = rustix::fs::statvfs(path)?;
    let bytes = |blocks| stat.f_frsize.checked_mul(blocks).ok_or_else(|| io::Error::other("Filesystem capacity overflow"));
    Ok((bytes(stat.f_blocks)?, bytes(stat.f_bavail)?))
}

#[cfg(windows)]
pub fn volume_capacity(path: &Path) -> io::Result<(u64, u64)> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let mut wide: Vec<_> = path.as_os_str().encode_wide().collect();
    if wide.contains(&0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid directory",
        ));
    }
    wide.push(0);
    let mut bytes = 0;
    let mut total = 0;
    // The input is NUL-terminated and the output remains valid for this synchronous call.
    if unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut bytes,
            &mut total,
            std::ptr::null_mut(),
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok((total, bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_capacity_for_existing_directory_only() {
        let path = std::env::current_dir().unwrap();
        assert!(available_bytes(&path).is_ok());
        assert!(available_bytes(&path.join("missing-capacity-test-directory")).is_err());
    }
}
