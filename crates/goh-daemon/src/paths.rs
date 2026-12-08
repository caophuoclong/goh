//! Socket location and creation. The parent directory must be ours and private (0700 on Unix; on Windows it is under
//! your profile, whose ACL keeps others out).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::sys::{UnixListener, UnixStream};

pub fn socket_path() -> PathBuf {
    if let Some(p) = std::env::var_os("GOH_SOCKET") {
        return p.into();
    }
    let dir = match std::env::var_os("XDG_RUNTIME_DIR") {
        Some(d) => PathBuf::from(d).join("goh"),
        None => default_dir(),
    };
    dir.join("gohd.sock")
}

#[cfg(unix)]
fn default_dir() -> PathBuf {
    PathBuf::from(format!("/tmp/goh-{}", euid()))
}

/// As adapters/powershell/goh.ps1 decides it. Under your profile but not in AppData: Windows redirects AppData for
/// the programs a packaged (MSIX) app starts, and a socket cannot be reached through that redirection.
#[cfg(windows)]
fn default_dir() -> PathBuf {
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    home.join(r".local\state\goh")
}

#[cfg(unix)]
fn euid() -> u32 {
    // SAFETY: geteuid has no preconditions and cannot fail.
    unsafe { libc::geteuid() }
}

#[cfg(unix)]
fn prepare_dir(dir: &Path) -> io::Result<()> {
    use std::os::unix::fs::{DirBuilderExt, MetadataExt};
    match fs::DirBuilder::new().mode(0o700).create(dir) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e),
    }
    let meta = fs::symlink_metadata(dir)?;
    if !meta.is_dir() || meta.uid() != euid() || meta.mode() & 0o077 != 0 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("{} must be a directory owned by you with mode 0700", dir.display()),
        ));
    }
    Ok(())
}

#[cfg(windows)]
fn prepare_dir(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)
}

/// Bind the socket (0600). `Ok(None)` means a live daemon already owns it.
pub fn bind(path: &Path) -> io::Result<Option<UnixListener>> {
    let dir = path.parent().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "socket path has no parent"))?;
    prepare_dir(dir)?;
    // Not `exists()`: on Windows a socket file cannot be followed, so it would be reported missing.
    if fs::symlink_metadata(path).is_ok() {
        if UnixStream::connect(path).is_ok() {
            return Ok(None);
        }
        fs::remove_file(path)?; // stale socket from a dead daemon
    }
    let listener = UnixListener::bind(path)?;
    #[cfg(unix)]
    fs::set_permissions(path, std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
    Ok(Some(listener))
}

/// What tells this socket file from another one at the same path.
fn identity(socket: &Path) -> Option<u64> {
    let meta = fs::symlink_metadata(socket).ok()?;
    #[cfg(unix)]
    let id = std::os::unix::fs::MetadataExt::ino(&meta);
    #[cfg(windows)]
    // Not the creation time: NTFS gives a file created again under the same name the old one's.
    let id = std::os::windows::fs::MetadataExt::last_write_time(&meta);
    Some(id)
}

/// End the process once `socket` is gone or is another file: nothing can reach this daemon any more (its folder was
/// removed, as a test's temporary one is, or a newer daemon took the path). Checked every 2 s on its own thread.
pub fn exit_when_orphaned(socket: PathBuf) {
    let Some(own) = identity(&socket) else { return };
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(2));
        if identity(&socket) != Some(own) {
            crate::log::line("the socket was removed or replaced: exiting");
            std::process::exit(0);
        }
    });
}
