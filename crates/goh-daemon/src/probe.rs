//! Ask the terminal for its default foreground/background (OSC 10/11) on the controlling tty.
//!
//! Safety rails (docs/05, docs/07): only runs on a real tty, bounded by a deadline (plus at most one
//! 100ms read) and a byte cap,
//! reads only what the terminal sends back, keeps nothing but well-formed colour replies, and always
//! restores the terminal mode. Callers should run it between prompts, not while the user is typing:
//! typeahead that arrives during the window is consumed.

//!
//! On Windows the console (`CONIN$`, `CONOUT$`) stands in for the tty, with virtual-terminal input and output.

#[cfg(windows)]
use std::io;
#[cfg(windows)]
use std::time::Duration;

#[cfg(windows)]
use goh_theme::osc::Replies;

#[cfg(windows)]
pub fn query_colors(timeout: Duration) -> io::Result<Replies> {
    use std::fs::OpenOptions;
    use std::io::Write;
    use std::os::windows::io::AsRawHandle;
    use std::time::Instant;

    use goh_theme::osc::{parse_replies, MAX_INPUT};
    use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
    use windows::Win32::System::Console::{
        GetConsoleMode, ReadConsoleInputW, SetConsoleMode, CONSOLE_MODE, ENABLE_PROCESSED_OUTPUT,
        ENABLE_VIRTUAL_TERMINAL_INPUT, ENABLE_VIRTUAL_TERMINAL_PROCESSING, INPUT_RECORD, KEY_EVENT,
    };
    use windows::Win32::System::Threading::WaitForSingleObject;

    /// A console mode, put back on drop.
    struct Restore(HANDLE, CONSOLE_MODE);
    impl Drop for Restore {
        fn drop(&mut self) {
            // SAFETY: restores the mode read before it was changed, on a handle that is still open.
            let _ = unsafe { SetConsoleMode(self.0, self.1) };
        }
    }

    let open = |name| OpenOptions::new().read(true).write(true).open(name);
    let (input, mut output) = (open("CONIN$")?, open("CONOUT$")?);
    let (from, to) = (HANDLE(input.as_raw_handle()), HANDLE(output.as_raw_handle()));
    let (mut in_mode, mut out_mode) = (CONSOLE_MODE::default(), CONSOLE_MODE::default());
    // SAFETY: both handles are open console handles and the out-pointers are live.
    unsafe {
        GetConsoleMode(from, &mut in_mode).map_err(io::Error::other)?;
        GetConsoleMode(to, &mut out_mode).map_err(io::Error::other)?;
    }
    let _in = Restore(from, in_mode);
    let _out = Restore(to, out_mode);
    // SAFETY: as above. Raw input: no line editing or echo, replies arrive as characters.
    unsafe {
        SetConsoleMode(from, ENABLE_VIRTUAL_TERMINAL_INPUT).map_err(io::Error::other)?;
        SetConsoleMode(to, out_mode | ENABLE_PROCESSED_OUTPUT | ENABLE_VIRTUAL_TERMINAL_PROCESSING).map_err(io::Error::other)?;
    }
    output.write_all(b"\x1b]10;?\x07\x1b]11;?\x07")?;
    output.flush()?;

    let deadline = Instant::now() + timeout;
    let mut buf = Vec::with_capacity(256);
    while buf.len() < MAX_INPUT {
        let left = deadline.saturating_duration_since(Instant::now()).as_millis() as u32;
        // SAFETY: waits on our open input handle.
        if left == 0 || unsafe { WaitForSingleObject(from, left) } != WAIT_OBJECT_0 {
            break;
        }
        let mut records = [INPUT_RECORD::default(); 64];
        let mut read = 0u32;
        // SAFETY: the buffer and the count outlive the call.
        unsafe { ReadConsoleInputW(from, &mut records, &mut read).map_err(io::Error::other)? };
        for record in &records[..read as usize] {
            if u32::from(record.EventType) != KEY_EVENT {
                continue;
            }
            // SAFETY: the event type says which member of the union is set.
            let key = unsafe { record.Event.KeyEvent };
            // SAFETY: the wide-character member is the one ReadConsoleInputW fills.
            let unit = unsafe { key.uChar.UnicodeChar };
            // The replies are ASCII.
            if key.bKeyDown.as_bool() && (1..128).contains(&unit) {
                buf.push(unit as u8);
            }
        }
        if parse_replies(&buf).complete() {
            break;
        }
    }
    Ok(parse_replies(&buf))
}

#[cfg(unix)]
pub use unix::query_colors;

#[cfg(unix)]
mod unix {
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::os::fd::AsRawFd;
use std::time::{Duration, Instant};

use goh_theme::osc::{parse_replies, Replies, MAX_INPUT};

const QUERY: &[u8] = b"\x1b]10;?\x07\x1b]11;?\x07";

/// Puts the tty in raw mode (no echo, no line buffering) and restores it on drop.
struct RawMode {
    fd: i32,
    saved: libc::termios,
}

impl RawMode {
    fn enter(fd: i32) -> io::Result<RawMode> {
        // SAFETY: `termios` is plain old data; tcgetattr fills it or returns an error.
        let mut saved: libc::termios = unsafe { std::mem::zeroed() };
        if unsafe { libc::tcgetattr(fd, &mut saved) } != 0 {
            return Err(io::Error::last_os_error());
        }
        let mut raw = saved;
        unsafe { libc::cfmakeraw(&mut raw) };
        raw.c_cc[libc::VMIN] = 0;
        // Each read waits up to 100ms for a byte. (poll/select on /dev/tty are unreliable on macOS.)
        raw.c_cc[libc::VTIME] = 1;
        if unsafe { libc::tcsetattr(fd, libc::TCSANOW, &raw) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(RawMode { fd, saved })
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        // SAFETY: restores the attributes read in `enter`.
        unsafe { libc::tcsetattr(self.fd, libc::TCSANOW, &self.saved) };
    }
}

/// Query the terminal. `Err` means "could not ask" (no tty); an empty `Replies` means "asked, no answer".
pub fn query_colors(timeout: Duration) -> io::Result<Replies> {
    let mut tty = OpenOptions::new().read(true).write(true).open("/dev/tty")?;
    let fd = tty.as_raw_fd();
    let _raw = RawMode::enter(fd)?;
    tty.write_all(QUERY)?;
    tty.flush()?;

    let deadline = Instant::now() + timeout;
    let mut buf = Vec::with_capacity(256);
    while Instant::now() < deadline && buf.len() < MAX_INPUT {
        let mut chunk = [0u8; 128];
        // SAFETY: reads at most chunk.len() bytes into a live buffer.
        let n = unsafe { libc::read(fd, chunk.as_mut_ptr().cast(), chunk.len()) };
        if n < 0 && io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
            break;
        }
        if n > 0 {
            buf.extend_from_slice(&chunk[..n as usize]);
            if parse_replies(&buf).complete() {
                break;
            }
        }
    }
    Ok(parse_replies(&buf))
}
}
