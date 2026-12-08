//! Where is the caret on screen? (docs/docs/18, S-04)
//!
//! Sources are macOS Accessibility, on Linux AT-SPI terminal text plus X11 window identity, and on Windows UI
//! Automation in Windows Terminal. Everything else is `Unverified`; overlays must never be drawn for an unverified anchor.
//! macOS coordinates are global screen points. Linux coordinates are X11 physical pixels;
//! popup surfaces must use the same scale and top-left origin. Windows coordinates are physical pixels divided by
//! [`Anchor::scale`], the scale of the display that holds the caret.

pub mod linux;
mod gate;
mod retry;
mod rules;
#[cfg(target_os = "macos")]
mod ax;
#[cfg(windows)]
mod win;

pub use gate::{check_env, check_windows_env};
pub use retry::{retry, settle_from};
pub use rules::{caret_from_rect, App, Caret, Rect, Reason};

/// Opaque identity of a terminal window and its focused text element, retained across caret reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Focus {
    #[cfg(target_os = "macos")]
    pub(crate) inner: ax::Focus,
    #[cfg(target_os = "linux")]
    pub(crate) inner: linux::Focus,
    #[cfg(windows)]
    pub(crate) inner: win::Focus,
}

/// A caret position tied to the particular terminal window and text element that owns it.
#[derive(Debug, Clone, PartialEq)]
pub struct Anchor {
    pub app: App,
    pub caret: Caret,
    pub display: Rect,
    pub focus: Focus,
    /// Physical pixels per unit of `caret` and `display`, for a surface placed in physical pixels (Windows). 1 where
    /// the coordinates already are the surface's own.
    pub scale: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Verified(Anchor),
    Unverified(Reason),
}

/// How [`locate_with`] may find what it needs.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Options {
    /// The terminal's cell height in points, if the caller already knows it (iTerm2 needs it).
    pub cell_height: Option<f64>,
    /// May the provider ask the terminal for it on the tty? Only safe when nothing else is reading
    /// the terminal: the reply arrives as input, so a shell's line editor would take it as typing.
    pub allow_tty_query: bool,
}

/// Ask the system for the caret of the focused terminal, asking the tty if needed (for use at a
/// prompt or from a command line). Never panics; any doubt is `Unverified`.
pub fn locate() -> Outcome {
    locate_traced().0
}

/// Like [`locate`], plus the steps taken (for `goh-popup --resolve`).
pub fn locate_traced() -> (Outcome, Vec<String>) {
    locate_with(&Options { cell_height: None, allow_tty_query: true })
}

pub fn locate_with(opts: &Options) -> (Outcome, Vec<String>) {
    #[cfg(target_os = "macos")]
    {
        ax::locate_traced(opts)
    }
    #[cfg(target_os = "linux")]
    {
        let _ = opts;
        linux::locate()
    }
    #[cfg(windows)]
    {
        let _ = opts;
        win::locate()
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    {
        let _ = opts;
        (Outcome::Unverified(Reason::UnsupportedPlatform), Vec::new())
    }
}

/// Top-left of the window `focus` belongs to, read now. One lookup, unlike [`locate_with`], so a caller can
/// follow a moving window without reading the caret again. `None` if it cannot be read (or on Linux).
pub fn window_origin(focus: &Focus) -> Option<(f64, f64)> {
    #[cfg(target_os = "macos")]
    {
        ax::window_origin(&focus.inner)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = focus;
        None
    }
}

/// May this process use the Accessibility API? The answer belongs to the terminal app running it.
/// `None` where there is no such permission (not macOS).
pub fn accessibility_trusted() -> Option<bool> {
    #[cfg(target_os = "macos")]
    {
        Some(ax::is_trusted())
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

/// Shows macOS's own Accessibility prompt for the terminal app (it then appears in the list).
pub fn request_accessibility() {
    #[cfg(target_os = "macos")]
    {
        ax::request_trust();
    }
}

/// Raw Accessibility facts about the focused app's focused element (for `goh-popup --probe`).
pub fn probe() -> Vec<String> {
    #[cfg(target_os = "macos")]
    {
        ax::probe()
    }
    #[cfg(any(target_os = "linux", windows))]
    {
        let (outcome, mut trace) = locate_with(&Options::default());
        trace.push(format!("{outcome:?}"));
        trace
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    {
        vec!["unsupported platform".to_string()]
    }
}

/// iTerm2's cell height in points, asked on the controlling tty (bounded, about 100 ms). Call it only
/// between prompts, never while a line editor is reading the terminal.
pub fn iterm_cell_height() -> Option<f64> {
    #[cfg(target_os = "macos")]
    {
        ax::iterm_cell_height()
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}
