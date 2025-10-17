use crate::error::MktempError;
use crate::template::Template;
use std::fs::{self, OpenOptions};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

pub enum CreateMode {
    File,
    Directory,
}

#[cfg(unix)]
fn get_umask() -> u32 {
    unsafe {
        let mask = libc::umask(0);
        libc::umask(mask);
        mask as u32
    }
}

#[cfg(not(unix))]
#[allow(dead_code)]
fn get_umask() -> u32 {
    0
}

pub fn create_temp(
    base_dir: &Path,
    template: &Template,
    mode: CreateMode,
    dry_run: bool,
) -> Result<PathBuf, MktempError> {
    const MAX_ATTEMPTS: usize = 100;

    for _ in 0..MAX_ATTEMPTS {
        let name = template.generate_name();
        let path = base_dir.join(&name);

        if dry_run {
            return Ok(path);
        }

        let result = match mode {
            CreateMode::File => create_file(&path),
            CreateMode::Directory => create_directory(&path),
        };

        match result {
            Ok(()) => return Ok(path),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(MktempError::CreateFailed(e)),
        }
    }

    Err(MktempError::TooManyAttempts)
}

fn create_file(path: &Path) -> std::io::Result<()> {
    let _file = OpenOptions::new().write(true).create_new(true).open(path)?;

    #[cfg(unix)]
    {
        let umask = get_umask();
        let mode = 0o600 & !umask;
        let permissions = fs::Permissions::from_mode(mode);
        fs::set_permissions(path, permissions)?;
    }

    Ok(())
}

fn create_directory(path: &Path) -> std::io::Result<()> {
    fs::create_dir(path)?;

    #[cfg(unix)]
    {
        let umask = get_umask();
        let mode = 0o700 & !umask;
        let permissions = fs::Permissions::from_mode(mode);
        fs::set_permissions(path, permissions)?;
    }

    Ok(())
}
