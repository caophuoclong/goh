//! Starting and stopping the daemon from the command line (`goh start | stop | restart | reload | status`).

use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use crate::sys::UnixStream;

/// Start `gohd` (next to the running executable) detached from this terminal.
pub fn spawn() -> io::Result<()> {
    os::spawn(&std::env::current_exe()?.with_file_name(crate::sys::exe("gohd")))
}

/// Wait (bounded) until the socket accepts connections.
pub fn wait_until_up(sock: &Path, limit: Duration) -> bool {
    wait(limit, || UnixStream::connect(sock).is_ok())
}

/// Wait (bounded) until a daemon that was just started answers. It binds the socket before it loads the
/// specs, so a request sent as soon as the socket is up can outlast the client's timeout on a busy machine.
pub fn wait_until_ready(sock: &Path, limit: Duration) -> bool {
    wait(limit, || crate::client::hello(sock).is_ok())
}

fn wait(limit: Duration, mut done: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + limit;
    while Instant::now() < deadline {
        if done() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    false
}

/// pid of the daemon behind `sock`, if one answers there.
pub fn running(sock: &Path) -> Option<i32> {
    os::running(sock)
}

/// Stop the daemon behind `sock`. `Ok(None)`: none was running. `Ok(Some(pid))`: it is gone.
pub fn stop(sock: &Path) -> io::Result<Option<i32>> {
    let Some(pid) = running(sock) else { return Ok(None) };
    os::end(pid)?;
    if !wait(Duration::from_secs(2), || UnixStream::connect(sock).is_err()) {
        return Err(io::Error::other(format!("gohd (pid {pid}) did not stop within 2 s")));
    }
    let _ = std::fs::remove_file(sock);
    Ok(Some(pid))
}

#[cfg(unix)]
mod os {
    use std::io;
    use std::os::fd::AsRawFd;
    use std::os::unix::process::CommandExt;
    use std::path::Path;
    use std::process::{Command, Stdio};

    use crate::sys::UnixStream;

    pub fn spawn(gohd: &Path) -> io::Result<()> {
        Command::new(gohd).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0).spawn().map(|_| ())
    }

    /// The process on the other end of a connected socket. The socket's directory is private (0700), so it
    /// is ours, but the name is still checked before anything is signalled.
    fn peer_pid(stream: &UnixStream) -> Option<i32> {
        let fd = stream.as_raw_fd();
        let mut pid: libc::pid_t = 0;
        let mut len = std::mem::size_of::<libc::pid_t>() as libc::socklen_t;
        #[cfg(target_os = "macos")]
        // SAFETY: valid fd; `pid` and `len` describe a pid_t-sized buffer. LOCAL_PEERPID is 0x002 at SOL_LOCAL (0).
        let r = unsafe { libc::getsockopt(fd, 0, 0x002, (&mut pid as *mut libc::pid_t).cast(), &mut len) };
        #[cfg(not(target_os = "macos"))]
        let r = {
            let mut cred: libc::ucred = unsafe { std::mem::zeroed() };
            let mut l = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
            // SAFETY: valid fd; `cred` is a ucred-sized buffer.
            let r = unsafe { libc::getsockopt(fd, libc::SOL_SOCKET, libc::SO_PEERCRED, (&mut cred as *mut libc::ucred).cast(), &mut l) };
            pid = cred.pid;
            let _ = &mut len;
            r
        };
        (r == 0 && pid > 0).then_some(pid)
    }

    /// By process name, not executable path: an upgrade deletes the old binary under a daemon that is still
    /// running, and its path can then no longer be read (macOS) or ends in " (deleted)" (Linux).
    fn is_gohd(pid: i32) -> bool {
        #[cfg(target_os = "macos")]
        let name = {
            let mut buf = [0u8; 64];
            // SAFETY: buffer length is passed alongside the pointer.
            let n = unsafe { libc::proc_name(pid, buf.as_mut_ptr().cast(), buf.len() as u32) };
            (n > 0).then(|| String::from_utf8_lossy(&buf[..n as usize]).into_owned())
        };
        #[cfg(not(target_os = "macos"))]
        let name = std::fs::read_to_string(format!("/proc/{pid}/comm")).ok().map(|s| s.trim_end().to_string());
        name.is_some_and(|n| n == "gohd")
    }

    pub fn running(sock: &Path) -> Option<i32> {
        peer_pid(&UnixStream::connect(sock).ok()?).filter(|&p| is_gohd(p))
    }

    pub fn end(pid: i32) -> io::Result<()> {
        // SAFETY: plain signal to a process verified to be gohd.
        if unsafe { libc::kill(pid, libc::SIGTERM) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

#[cfg(windows)]
mod os {
    use std::io;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        CreateProcessW, OpenProcess, QueryFullProcessImageNameW, TerminateProcess, CREATE_NEW_PROCESS_GROUP,
        CREATE_NO_WINDOW, PROCESS_INFORMATION, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
        STARTUPINFOW,
    };

    /// No console of ours, no Ctrl+C from it and none of our handles. `std::process::Command` always lets the child
    /// inherit them, and the daemon would then hold open whatever pipe our caller reads (a shell capturing
    /// `goh menu`, `install.ps1 | ...`), so that read would not end until the daemon exits. It starts in its own
    /// folder: a process keeps its current folder from being deleted or renamed.
    pub fn spawn(gohd: &Path) -> io::Result<()> {
        let mut line: Vec<u16> = std::iter::once(u16::from(b'"')).chain(gohd.as_os_str().encode_wide()).chain([u16::from(b'"'), 0]).collect();
        let folder: Vec<u16> = gohd.parent().unwrap_or(gohd).as_os_str().encode_wide().chain([0]).collect();
        let startup = STARTUPINFOW { cb: std::mem::size_of::<STARTUPINFOW>() as u32, ..Default::default() };
        let mut started = PROCESS_INFORMATION::default();
        // SAFETY: the strings are NUL-terminated and outlive the call; both returned handles are closed.
        unsafe {
            CreateProcessW(
                PCWSTR::null(),
                Some(PWSTR(line.as_mut_ptr())),
                None,
                None,
                false,
                CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP,
                None,
                PCWSTR(folder.as_ptr()),
                &startup,
                &mut started,
            )
            .map_err(io::Error::other)?;
            let _ = CloseHandle(started.hThread);
            let _ = CloseHandle(started.hProcess);
        }
        Ok(())
    }

    fn is_gohd(pid: u32) -> bool {
        // SAFETY: the handle is closed after use; the buffer and its length outlive the call.
        unsafe {
            let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return false };
            let mut buf = [0u16; 1024];
            let mut len = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).is_ok();
            let _ = CloseHandle(process);
            let path = String::from_utf16_lossy(&buf[..len as usize]);
            ok && Path::new(&path).file_stem().is_some_and(|n| n.eq_ignore_ascii_case("gohd"))
        }
    }

    /// Windows sockets do not say who is on the other end: the daemon is asked, and the answer's process checked.
    pub fn running(sock: &Path) -> Option<i32> {
        let (_, pid) = crate::client::hello(sock).ok()?;
        is_gohd(pid).then(|| i32::try_from(pid).ok()).flatten()
    }

    pub fn end(pid: i32) -> io::Result<()> {
        // SAFETY: ends a process verified to be gohd; the handle is closed after use.
        unsafe {
            let process = OpenProcess(PROCESS_TERMINATE, false, pid as u32).map_err(io::Error::other)?;
            let ended = TerminateProcess(process, 0).map_err(io::Error::other);
            let _ = CloseHandle(process);
            ended
        }
    }
}
