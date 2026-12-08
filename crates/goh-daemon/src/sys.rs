//! What differs between Unix and Windows and is needed in more than one place.
//!
//! The daemon speaks over a Unix-domain socket on both (Windows 10 1803 and later has them). On Windows the socket
//! sits in `%USERPROFILE%\.local\state\goh`, whose inherited ACL already limits it to you, SYSTEM and
//! administrators.

use std::fs::OpenOptions;
use std::path::Path;

#[cfg(unix)]
pub use std::os::unix::net::{UnixListener, UnixStream};
#[cfg(windows)]
pub use uds_windows::{UnixListener, UnixStream};

/// Call first in `main`: Windows has no `HOME`, which every file location here is built from.
pub fn init() {
    #[cfg(windows)]
    if std::env::var_os("HOME").is_none_or(|h| h.is_empty()) {
        if let Some(profile) = std::env::var_os("USERPROFILE") {
            std::env::set_var("HOME", profile);
        }
    }
}

/// A file created through `options` is readable by you alone. On Windows the folder's ACL already says so.
pub fn private(options: &mut OpenOptions) -> &mut OpenOptions {
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(options, 0o600);
    options
}

/// The file name of a program of this name: `gohd` is `gohd.exe` on Windows.
pub fn exe(name: &str) -> String {
    format!("{name}{}", std::env::consts::EXE_SUFFIX)
}

/// A folder only you can enter, with its parents. An existing one is left as it is.
pub fn private_dir_all(dir: &Path) -> std::io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(dir)
}
