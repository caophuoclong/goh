//! `goh-popup`: draws the suggestion popup in a small borderless window.
//!
//! Presentational (docs/07): it draws newline-delimited JSON frames at the supplied anchor. Wheel
//! navigation requests go back to the adapter; only a confirmed frame changes selection. The popup
//! never takes keyboard focus and never inserts text.
//! Whether an overlay may be drawn at all is decided by the caller with `goh_popup::display`.
//!
//!   {"type":"show","state":{...},"anchor":"auto","mode":"auto","theme":{...},"max_rows":8}
//!   {"type":"hide"}   {"type":"quit"}
//!
//! `"anchor":"auto"` asks the Accessibility API for the caret (verified apps only; see goh-anchor);
//! the display-mode gate then decides overlay or inline, and a decision line is printed on stdout.
//! `"anchor":{"x":..,"y":..,"line_height":..}` is a position vouched for by the caller (tests, demos).
//! Without a verified anchor nothing is drawn.
//!
//! Flags: `--resolve` prints the decision for the focused terminal and exits (no window);
//! `--screenshot out.png` saves the first drawn frame and exits.

#[cfg(target_os = "macos")]
mod coretext;
#[cfg(any(target_os = "macos", test))]
mod scroll;

use std::collections::HashMap;
use std::io::BufRead;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Stroke, StrokeKind, vec2};
use goh_anchor::{Caret, Outcome, Rect as Screen};
use goh_popup::display::{self, Anchor as AnchorState, Capabilities, Display, Mode as DisplayMode};
use goh_popup::model::{self, Guide, View, CELL_WIDTH, FOOTER_HEIGHT, GUIDE_COLS, PAD, ROW_HEIGHT};
use goh_popup::font::{self, TermFont};
use goh_popup::icons::Icon;
use goh_popup::placement::{self, Placement};
use goh_popup::watch::{follow, plan_tick, TickAction};
use goh_theme::{Mode, Rgb, Terminal};
use serde::Deserialize;

const RADIUS_POPUP: u8 = 6;
const RADIUS_ROW: u8 = 4;
const FONT: f32 = 13.0;
const FONT_MIN: f32 = 10.0;
const FONT_MAX: f32 = 18.0;
/// How often an open menu is re-checked against the terminal's state.
const TICK: Duration = Duration::from_millis(50);
/// How often to re-check while the terminal window is moving: about once per display frame.
const FOLLOW_TICK: Duration = Duration::from_millis(16);

// Frames are short-lived and sent one at a time, so the size difference does not matter.
#[allow(clippy::large_enum_variant)]
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Frame {
    Show(Request),
    Hide,
    Quit,
}

/// Everything a `show` frame says; kept so the popup can re-check it while the menu is open.
#[derive(Deserialize, Clone)]
struct Request {
    state: model::State,
    anchor: Option<AnchorSpec>,
    #[serde(default)]
    mode: DisplayMode,
    #[serde(default)]
    theme: HashMap<String, String>,
    #[serde(default = "default_rows")]
    max_rows: usize,
    #[serde(default)]
    enter_accepts: bool,
    /// Only used with a manual anchor that has no `screen`.
    #[serde(default = "default_width")]
    available_width: f32,
    /// The terminal's cell height in points, when the sender knows it (iTerm2 needs it).
    #[serde(default)]
    cell_height: Option<f64>,
    /// Allow asking the terminal for its cell height on the tty. Off by default: when a shell's
    /// line editor is reading the terminal, the reply would be taken as typing.
    #[serde(default)]
    tty_query: bool,
}

#[derive(Deserialize, Clone)]
#[serde(untagged)]
enum AnchorSpec {
    Manual(ManualAnchor),
    Keyword(String),
}

#[derive(Deserialize, Clone, Copy)]
struct ManualAnchor {
    x: f64,
    y: f64,
    #[serde(default)]
    line_height: f64,
    screen: Option<[f64; 4]>,
}

fn default_rows() -> usize {
    8
}
fn default_width() -> f32 {
    800.0
}

struct Colors {
    base: Color32,
    selected: Color32,
    border: Color32,
    primary: Color32,
    muted: Color32,
    accent: Color32,
    matched: Color32,
    /// Warnings on risky suggestions: a red that reads on this surface.
    warning: Color32,
}

impl Colors {
    /// Frame tokens win; anything missing comes from the design system's dark theme.
    fn from(theme: &HashMap<String, String>) -> Colors {
        let fallback = goh_theme::resolve(Mode::Dark, &Terminal::default()).tokens;
        let pick = |name: &str, default: Rgb| {
            let c = theme.get(name).and_then(|h| Rgb::from_hex(h)).unwrap_or(default);
            Color32::from_rgb(c.0[0], c.0[1], c.0[2])
        };
        Colors {
            base: pick("surface-base", fallback.surface_base),
            selected: pick("surface-selected", fallback.surface_selected),
            border: pick("border-subtle", fallback.border_subtle),
            primary: pick("text-primary", fallback.text_primary),
            muted: pick("text-muted", fallback.text_muted),
            accent: pick("accent", fallback.accent),
            matched: pick("text-match", fallback.text_match),
            warning: warning_on(pick("surface-base", fallback.surface_base)),
        }
    }
}

/// Light red on a dark surface, dark red on a light one.
fn warning_on(base: Color32) -> Color32 {
    let luma = 0.2126 * f32::from(base.r()) + 0.7152 * f32::from(base.g()) + 0.0722 * f32::from(base.b());
    if luma < 128.0 { Color32::from_rgb(0xff, 0x6b, 0x6b) } else { Color32::from_rgb(0xc6, 0x28, 0x28) }
}

struct Shown {
    enter_accepts: bool,
    view: View,
    colors: Colors,
}

struct Resolved {
    view: View,
    at: Placement,
    /// Physical pixels per point where `at` is (see `goh_anchor::Anchor::scale`).
    scale: f64,
    reason: &'static str,
    focus: Option<goh_anchor::Focus>,
}

struct App {
    #[cfg(target_os = "macos")]
    scroll: Option<scroll::Monitor>,
    /// Shown, moved and hidden by hand on Windows (see platform/windows.rs).
    #[cfg(windows)]
    window: Option<goh_popup::platform::windows::Window>,
    frames: Receiver<Frame>,
    shown: Option<Shown>,
    /// The menu currently open (until `hide`), re-checked every TICK.
    last: Option<Request>,
    /// The window and terminal text element that first showed this menu. Never follow another tab.
    owner: Option<goh_anchor::Focus>,
    visible: bool,
    at: Option<Placement>,
    /// Top-left of the owner's window when the popup was put at `at`; a change is a window move.
    origin: Option<(f64, f64)>,
    /// The window moved at the last check: check again sooner.
    following: bool,
    last_tick: Instant,
    drawn: u32,
    screenshot: Option<PathBuf>,
    shot_rx: Receiver<Arc<egui::ColorImage>>,
    shot_tx: Sender<Arc<egui::ColorImage>>,
    shot_requested: bool,
}

impl App {
    fn apply(&mut self, ctx: &egui::Context, frame: Frame) {
        match frame {
            Frame::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Frame::Hide => {
                self.last = None;
                self.owner = None;
                self.hide_window(ctx);
            }
            Frame::Show(req) => {
                let mut watch = true;
                match resolve_request(&req) {
                    Err(reason) => {
                        if self.owner.is_none() {
                            emit(serde_json::json!({"type": "decision", "display": "inline", "reason": reason}));
                            watch = false;
                        }
                        self.hide_window(ctx);
                    }
                    Ok(r) => {
                        if self.owns_focus(&r.focus) {
                            if self.owner.is_none() { self.owner = r.focus; }
                            emit(serde_json::json!({"type": "decision", "display": "overlay", "reason": r.reason,
                                "x": r.at.x, "y": r.at.y, "above": r.at.above, "mouse_scroll": self.mouse_scroll()}));
                            self.show_window(ctx, r.view, r.at, r.scale, &req.theme, &req.state.id, req.enter_accepts);
                            self.origin = self.owner.as_ref().and_then(goh_anchor::window_origin);
                        } else {
                            self.hide_window(ctx);
                        }
                    }
                }
                self.last = watch.then_some(req);
                self.last_tick = Instant::now();
            }
        }
    }

    fn owns_focus(&self, focus: &Option<goh_anchor::Focus>) -> bool {
        self.owner.as_ref().is_none_or(|owner| focus.as_ref() == Some(owner))
    }

    fn mouse_scroll(&self) -> bool {
        #[cfg(target_os = "macos")]
        { self.scroll.is_some() }
        #[cfg(not(target_os = "macos"))]
        { false }
    }

    #[allow(clippy::too_many_arguments)]
    fn show_window(&mut self, ctx: &egui::Context, view: View, at: Placement, scale: f64, theme: &HashMap<String, String>, _id: &str, enter_accepts: bool) {
        #[cfg(target_os = "macos")]
        if let Some(scroll) = &self.scroll {
            scroll.target(_id, Screen { x: at.x, y: at.y, w: view.width.into(), h: view.height.into() });
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(view.width, view.height)));
        self.place_window(ctx, at, scale, true);
        self.shown = Some(Shown { enter_accepts, view, colors: Colors::from(theme) });
        self.drawn = 0;
        self.visible = true;
        self.at = Some(at);
    }

    /// Move the window to `at` (and show it). On Windows by hand, so that showing it never activates it.
    fn place_window(&self, ctx: &egui::Context, at: Placement, _scale: f64, show: bool) {
        #[cfg(windows)]
        if let Some(window) = self.window {
            window.show_at(at.x, at.y, _scale);
            return;
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(Pos2::new(at.x as f32, at.y as f32)));
        if show {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        }
    }

    fn hide_window(&mut self, ctx: &egui::Context) {
        #[cfg(target_os = "macos")]
        if let Some(scroll) = &self.scroll { scroll.hide(); }
        self.shown = None;
        self.visible = false;
        self.at = None;
        self.origin = None;
        self.following = false;
        #[cfg(windows)]
        if let Some(window) = self.window {
            window.hide();
            return;
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
    }

    fn move_window(&mut self, ctx: &egui::Context, at: Placement, scale: f64, _id: &str) {
        self.place_window(ctx, at, scale, false);
        #[cfg(target_os = "macos")]
        if let (Some(scroll), Some(shown)) = (&self.scroll, &self.shown) {
            scroll.target(_id, Screen { x: at.x, y: at.y, w: shown.view.width.into(), h: shown.view.height.into() });
        }
        self.at = Some(at);
    }

    /// Re-check while a menu is open: hide if the terminal is no longer usable (minimised, hidden,
    /// another app focused), follow it if its window moved, come back if it returns. Silent: only
    /// explicit `show` frames produce a decision line.
    fn tick(&mut self, ctx: &egui::Context) {
        let Some(req) = self.last.clone() else { return };
        // While the window moves, follow it from its position alone; the full check waits until it stops.
        let origin = self.owner.as_ref().and_then(goh_anchor::window_origin);
        let moved = match (self.visible, self.at, self.origin, origin) {
            (true, Some(at), Some(from), Some(to)) => follow(at, from, to),
            _ => None,
        };
        self.following = moved.is_some();
        if let Some(at) = moved {
            // Only macOS reports a window origin, so only it gets here, and its scale is always 1.
            self.move_window(ctx, at, 1.0, &req.state.id);
            self.origin = origin;
            return;
        }
        let result = resolve_request(&req);
        let now = result.as_ref().ok().filter(|r| self.owns_focus(&r.focus)).map(|r| r.at);
        match (plan_tick(self.visible, self.at, now), result) {
            (TickAction::Hide, _) => self.hide_window(ctx),
            (TickAction::Show, Ok(r)) => self.show_window(ctx, r.view, r.at, r.scale, &req.theme, &req.state.id, req.enter_accepts),
            (TickAction::Move, Ok(r)) => self.move_window(ctx, r.at, r.scale, &req.state.id),
            _ => {}
        }
        if self.visible {
            self.origin = origin;
        }
    }
}

fn emit(v: serde_json::Value) {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{v}");
    let _ = out.flush();
}

fn resolve_request(r: &Request) -> Result<Resolved, String> {
    let opts = goh_anchor::Options { cell_height: r.cell_height, allow_tty_query: r.tty_query };
    resolve_show(&r.state, r.anchor.clone(), r.mode, r.max_rows, r.available_width, &opts)
}

/// Everything that decides whether, and where, the overlay is drawn. `Err` is the reason for inline.
fn resolve_show(
    state: &model::State,
    anchor: Option<AnchorSpec>,
    mode: DisplayMode,
    max_rows: usize,
    manual_width: f32,
    opts: &goh_anchor::Options,
) -> Result<Resolved, String> {
    let mut focus = None;
    let mut scale = 1.0;
    // Manual positions are vouched for by the caller; "auto" must come from a verified source.
    let (caret, screen, verified, width): (Caret, Screen, bool, f64) = match anchor {
        Some(AnchorSpec::Manual(m)) => {
            let screen = m.screen.map(|[x, y, w, h]| Screen { x, y, w, h }).unwrap_or(Screen { x: -1e6, y: -1e6, w: 2e6, h: 2e6 });
            let width = if m.screen.is_some() { placement::available_width(screen) } else { manual_width as f64 };
            (Caret { x: m.x, y: m.y, height: m.line_height }, screen, true, width)
        }
        Some(AnchorSpec::Keyword(k)) if k == "auto" => match goh_anchor::locate_with(opts).0 {
            Outcome::Verified(a) => {
                focus = Some(a.focus);
                scale = a.scale;
                (a.caret, a.display, true, placement::available_width(a.display))
            }
            Outcome::Unverified(reason) => return Err(resolve_reason(mode, reason.to_string())),
        },
        // `file:PATH`, for tests and demos: "x y line_height" in the file is a caller-vouched position
        // (like a manual anchor) that is re-read on every check; a missing or empty file means the
        // terminal is not usable (as if it were minimised).
        Some(AnchorSpec::Keyword(k)) if k.starts_with("file:") => {
            let text = std::fs::read_to_string(&k["file:".len()..]).map_err(|_| "anchor file not readable".to_string())?;
            let v: Vec<f64> = text.split_whitespace().filter_map(|t| t.parse().ok()).collect();
            let [x, y, h] = v[..] else { return Err("anchor file has no position".into()) };
            (Caret { x, y, height: h }, Screen { x: -1e6, y: -1e6, w: 2e6, h: 2e6 }, true, manual_width as f64)
        }
        _ => return Err("no caret anchor was supplied".into()),
    };
    let caps = Capabilities {
        anchor: if verified { AnchorState::Verified } else { AnchorState::Unverified },
        // Surface backend must preserve focus independently of caret verification.
        focus_safe: goh_popup::platform::focus_safe(),
        available_width: width as f32,
    };
    let decision = display::resolve(mode, &caps);
    if decision.display != Display::Overlay {
        return Err(decision.reason.to_string());
    }
    let view = model::view_with(state, max_rows, width as f32, cell_width()).ok_or_else(|| "nothing to show".to_string())?;
    let at = placement::place(caret, (view.width as f64, view.height as f64), screen);
    Ok(Resolved { view, at, scale, reason: decision.reason, focus })
}

fn resolve_reason(mode: DisplayMode, reason: String) -> String {
    if mode == DisplayMode::Overlay { format!("overlay requested but the caret position is not verified: {reason}") } else { reason }
}

/// `--resolve`: what would happen for the focused terminal right now? No window.
fn resolve_only() -> i32 {
    let (outcome, trace) = goh_anchor::locate_traced();
    let (decision, detail, code) = match outcome {
        Outcome::Verified(a) => {
            let caps = Capabilities {
                anchor: AnchorState::Verified,
                focus_safe: goh_popup::platform::focus_safe(),
                available_width: placement::available_width(a.display) as f32,
            };
            let d = display::resolve(DisplayMode::Auto, &caps);
            let code = if d.display == Display::Overlay { 0 } else { 1 };
            (d.reason.to_string(), serde_json::json!({
                "app": a.app.name(),
                "caret": {"x": a.caret.x, "y": a.caret.y, "height": a.caret.height},
                "display": {"x": a.display.x, "y": a.display.y, "w": a.display.w, "h": a.display.h},
                "scale": a.scale,
            }), code)
        }
        Outcome::Unverified(r) => (r.to_string(), serde_json::Value::Null, 1),
    };
    let display = if code == 0 { "overlay" } else { "inline" };
    println!("{}", serde_json::json!({"display": display, "reason": decision, "anchor": detail, "trace": trace}));
    code
}

/// Split `label` into (text, is_match) runs along the highlight ranges.
fn runs<'a>(label: &'a str, matches: &[[usize; 2]]) -> Vec<(&'a str, bool)> {
    let mut out = Vec::new();
    let mut at = 0;
    for &[s, e] in matches {
        if s > at {
            out.push((&label[at..s], false));
        }
        out.push((&label[s..e], true));
        at = e;
    }
    if at < label.len() {
        out.push((&label[at..], false));
    }
    out
}

/// An icon in its colour: a logo in its brand's (the text colour when the brand has none), the others muted.
fn icon(painter: &egui::Painter, icon: Icon, x: f32, mid: f32, font: &FontId, colors: &Colors) {
    let color = match icon.brand {
        Some(brand) => goh_theme::icons::brand_color(brand).and_then(Rgb::from_hex).map_or(colors.primary, |c| Color32::from_rgb(c.0[0], c.0[1], c.0[2])),
        None => colors.muted,
    };
    painter.text(Pos2::new(x, mid), Align2::LEFT_CENTER, icon.glyph, font.clone(), color);
}

fn draw(ui: &mut egui::Ui, v: &View, c: &Colors, enter_accepts: bool) {
    let full = ui.max_rect();
    let font = FontId::monospace(font_size());
    let small = FontId::monospace(font_size() - 1.0);
    let painter = ui.painter().clone();
    painter.rect(full, RADIUS_POPUP, c.base, Stroke::new(1.0, c.border), StrokeKind::Inside);

    let list_id = ui.scope_id().with(&v.listbox_id);
    ui.ctx().accesskit_node_builder(list_id, |n| n.set_role(egui::Role::ListBox));

    for (i, row) in v.rows.iter().enumerate() {
        let top = full.top() + i as f32 * ROW_HEIGHT;
        let r = Rect::from_min_size(Pos2::new(full.left() + 4.0, top + 2.0), vec2(full.width() - 8.0, ROW_HEIGHT - 4.0));
        if row.selected {
            painter.rect_filled(r, RADIUS_ROW, c.selected);
        }
        let mid = r.center().y;
        let mut x = full.left() + PAD; // the model's width assumes PAD on both sides
        painter.text(Pos2::new(x, mid), Align2::LEFT_CENTER, if row.selected { "❯" } else { " " }, font.clone(), c.accent);
        x += 2.0 * cell_width();
        // The folder tree: each level's line runs the row's full height, so the lines join from row to row, under the
        // middle of the parent's icon; a branch goes from it to this row's icon.
        let stroke = Stroke::new(1.0, c.muted.gamma_multiply(0.6));
        for g in &row.guides {
            let lx = (x + 0.5 * cell_width()).round() + 0.5;
            let branch = lx..=x + 1.6 * cell_width();
            match g {
                Guide::Line => {
                    painter.vline(lx, top..=top + ROW_HEIGHT, stroke);
                }
                Guide::Tee => {
                    painter.vline(lx, top..=top + ROW_HEIGHT, stroke);
                    painter.hline(branch, mid.round() + 0.5, stroke);
                }
                Guide::Last => {
                    painter.vline(lx, top..=mid.round() + 0.5, stroke);
                    painter.hline(branch, mid.round() + 0.5, stroke);
                }
                Guide::Blank => {}
            }
            x += GUIDE_COLS as f32 * cell_width();
        }
        if let Some(i) = row.icon {
            icon(&painter, i, x, mid, &font, c);
            x += 2.0 * cell_width();
        }

        for (text, is_match) in runs(&row.label, &row.matches) {
            let (color, underline) = if is_match { (c.matched, Stroke::new(1.0, c.matched)) } else { (c.primary, Stroke::NONE) };
            let galley = painter.layout_no_wrap(text.to_string(), font.clone(), color);
            let w = galley.size().x;
            painter.galley_with_override_text_color(Pos2::new(x, mid - galley.size().y / 2.0), galley, color);
            if underline != Stroke::NONE {
                painter.hline(x..=x + w, mid + 8.0, underline);
            }
            x += w;
        }
        if let Some(d) = &row.description {
            let x = x + 2.0 * cell_width();
            // A warning (`⚠ what it does — description`) is drawn in red, to be seen before it is picked.
            match d.strip_prefix('⚠').map(|_| d.split_once(" — ").unwrap_or((d.as_str(), ""))) {
                Some((warning, rest)) => {
                    let galley = painter.layout_no_wrap(warning.to_string(), font.clone(), c.warning);
                    let w = galley.size().x;
                    painter.galley_with_override_text_color(Pos2::new(x, mid - galley.size().y / 2.0), galley, c.warning);
                    if !rest.is_empty() {
                        painter.text(Pos2::new(x + w, mid), Align2::LEFT_CENTER, format!(" — {rest}"), font.clone(), c.muted);
                    }
                }
                None => {
                    painter.text(Pos2::new(x, mid), Align2::LEFT_CENTER, d, font.clone(), c.muted);
                }
            }
        }

        let id = ui.scope_id().with(&row.dom_id);
        let selected = row.selected;
        let name = row.accessible_name.clone();
        ui.ctx().accesskit_node_builder(id, |n| {
            n.set_role(egui::Role::ListBoxOption);
            n.set_label(name);
            n.set_selected(selected);
        });
    }

    // Footer: context on the left, position and key hints on the right.
    let fy = full.top() + v.rows.len() as f32 * ROW_HEIGHT;
    painter.hline(full.left() + 1.0..=full.right() - 1.0, fy, Stroke::new(1.0, c.border));
    let mid = fy + FOOTER_HEIGHT / 2.0;
    let mut context_x = full.left() + PAD + 4.0;
    if let Some(i) = goh_popup::icons::context(&v.context) {
        icon(&painter, i, context_x, mid, &small, c);
        context_x += 2.0 * cell_width();
    }
    painter.text(Pos2::new(context_x, mid), Align2::LEFT_CENTER, &v.context, small.clone(), c.muted);
    // On a folder → opens it rather than taking it; inside one ← goes back.
    let accept = match (enter_accepts, v.opens) {
        (true, false) => "Tab/↵/→",
        (false, false) => "Tab/→",
        (true, true) => "Tab/↵",
        (false, true) => "Tab",
    };
    let nav = format!("↑↓{}{}", if v.back { "←" } else { "" }, if v.opens { "→" } else { "" });
    let right = match &v.position {
        Some(p) => format!("{p}   {nav}  {accept}  Esc"),
        None => format!("{nav}  {accept}  Esc"),
    };
    painter.text(Pos2::new(full.right() - PAD - 4.0, mid), Align2::RIGHT_CENTER, right, small, c.muted);
}

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    /// Runs even while the window is hidden, so a `show` frame can bring it back.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Frames can queue up while typing is fast; only the newest one matters (each `show` costs an
        // Accessibility read), so apply just the last, unless a quit is waiting.
        let mut newest: Option<Frame> = None;
        while let Ok(f) = self.frames.try_recv() {
            if matches!(f, Frame::Quit) {
                newest = Some(f);
                break;
            }
            newest = Some(f);
        }
        if let Some(f) = newest {
            self.apply(ctx, f);
        }
        if self.last.is_some() {
            let every = if self.following { FOLLOW_TICK } else { TICK };
            if self.last_tick.elapsed() >= every {
                self.last_tick = Instant::now();
                self.tick(ctx);
            }
            let every = if self.following { FOLLOW_TICK } else { TICK };
            ctx.request_repaint_after(every.saturating_sub(self.last_tick.elapsed()));
        }
        #[cfg(target_os = "macos")]
        if let Some((id, delta)) = self.scroll.as_ref().and_then(scroll::Monitor::take) {
            if self.visible && self.last.as_ref().is_some_and(|r| r.state.id == id) {
                emit(serde_json::json!({"type": "navigate", "id": id, "delta": delta}));
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if let Some(s) = &self.shown {
            egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| draw(ui, &s.view, &s.colors, s.enter_accepts));
            self.drawn += 1;
            if self.screenshot.is_some() && self.drawn == 6 && !self.shot_requested {
                self.shot_requested = true;
                let tx = self.shot_tx.clone();
                ctx.request_screenshot(move |img| {
                    let _ = tx.send(img);
                });
            }
            if self.drawn < 8 {
                ctx.request_repaint();
            }
        }
        if let (Ok(img), Some(path)) = (self.shot_rx.try_recv(), &self.screenshot) {
            if let Err(e) = save_png(path, &img) {
                eprintln!("goh-popup: screenshot failed: {e}");
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if self.shot_requested {
            ctx.request_repaint();
        }
    }
}

fn save_png(path: &PathBuf, img: &egui::ColorImage) -> Result<(), Box<dyn std::error::Error>> {
    let file = std::io::BufWriter::new(std::fs::File::create(path)?);
    let mut enc = png::Encoder::new(file, img.width() as u32, img.height() as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let bytes: Vec<u8> = img.pixels.iter().flat_map(|p| p.to_srgba_unmultiplied()).collect();
    enc.write_header()?.write_image_data(&bytes)?;
    Ok(())
}

/// The terminal's own font, when it could be found: file bytes, the size to draw at and its cell width.
struct TerminalFont {
    bytes: Vec<u8>,
    size: f32,
    cell_width: f32,
}

static TERMINAL_FONT: std::sync::OnceLock<Option<TerminalFont>> = std::sync::OnceLock::new();

fn terminal_font() -> Option<&'static TerminalFont> {
    TERMINAL_FONT.get_or_init(load_terminal_font).as_ref()
}

fn font_size() -> f32 {
    terminal_font().map_or(FONT, |f| f.size)
}

fn cell_width() -> f32 {
    terminal_font().map_or(CELL_WIDTH, |f| f.cell_width)
}

/// What font the popup uses, first match wins: `GOH_POPUP_FONT` (`Name` or `Name:size`), then `popup.font` and
/// `popup.fontSize` in the config file (`goh config`), then the terminal's own settings (VS Code, iTerm2, Windows
/// Terminal).
/// Terminals that keep it somewhere unreadable (the Claude app, Terminal.app) get the built-in monospace.
fn configured_font() -> Option<TermFont> {
    if let Some(spec) = std::env::var("GOH_POPUP_FONT").ok().filter(|s| !s.is_empty()) {
        return font::parse_override(&spec);
    }
    let file = goh_theme::read_config();
    let popup = file.as_ref().and_then(|c| c.get("popup"));
    let size = popup.and_then(|p| p.get("fontSize")).and_then(|v| v.as_f64()).map(|s| s as f32);
    if let Some(name) = popup.and_then(|p| p.get("font")).and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()) {
        return Some(TermFont { families: vec![name.trim().to_string()], size });
    }
    #[cfg(windows)]
    if std::env::var_os("WT_SESSION").is_some() {
        let settings = goh_popup::platform::windows::terminal_settings();
        return Some(font::windows_terminal(settings.as_deref(), std::env::var("WT_PROFILE_ID").ok().as_deref()));
    }
    let home = PathBuf::from(std::env::var_os("HOME")?);
    match std::env::var("TERM_PROGRAM").ok()?.as_str() {
        "vscode" => font::vscode(&std::fs::read_to_string(home.join("Library/Application Support/Code/User/settings.json")).ok()?),
        "iTerm.app" => {
            // Only the keys needed: the whole file often holds dates and data, which have no JSON form.
            let prefs = home.join("Library/Preferences/com.googlecode.iterm2.plist");
            let extract = |key: &str, format: &str| {
                let out = std::process::Command::new("plutil").args(["-extract", key, format, "-o", "-"]).arg(&prefs).output().ok()?;
                out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
            };
            let profiles = extract("New Bookmarks", "json")?;
            let default_guid = extract("Default Bookmark Guid", "raw");
            font::iterm(&profiles, default_guid.as_deref(), std::env::var("ITERM_PROFILE").ok().as_deref())
                .map(|f| TermFont { size: f.size.or(size), ..f })
        }
        _ => None,
    }
}

#[cfg(target_os = "macos")]
fn load_terminal_font() -> Option<TerminalFont> {
    let wanted = configured_font()?;
    for family in &wanted.families {
        let want = font::normalize(family);
        let Some(path) = coretext::font_file(family, |n| font::normalize(n) == want) else { continue };
        let Ok(bytes) = std::fs::read(&path) else { continue };
        if bytes.len() > 32 << 20 {
            continue;
        }
        let size = wanted.size.unwrap_or(FONT).clamp(FONT_MIN, FONT_MAX);
        if let Some(cell_width) = font::cell_width(&bytes, size) {
            return Some(TerminalFont { bytes, size, cell_width });
        }
    }
    None
}

#[cfg(target_os = "linux")]
fn load_terminal_font() -> Option<TerminalFont> {
    let wanted = configured_font()?;
    for family in &wanted.families {
        let output = std::process::Command::new("fc-match").args(["-f", "%{file}", "--", family]).output().ok()?;
        if !output.status.success() { continue; }
        let path = String::from_utf8(output.stdout).ok()?;
        let Ok(metadata) = std::fs::metadata(&path) else { continue; };
        if metadata.len() > 32 << 20 { continue; }
        let Ok(bytes) = std::fs::read(&path) else { continue; };
        let size = wanted.size.unwrap_or(FONT).clamp(FONT_MIN, FONT_MAX);
        if let Some(cell_width) = font::cell_width(&bytes, size) {
            return Some(TerminalFont { bytes, size, cell_width });
        }
    }
    None
}

#[cfg(windows)]
fn load_terminal_font() -> Option<TerminalFont> {
    let wanted = configured_font()?;
    let installed = goh_popup::platform::windows::installed_fonts();
    for family in &wanted.families {
        let Some(path) = font::windows_font_file(&installed, family) else { continue };
        let Ok(metadata) = std::fs::metadata(path) else { continue };
        if metadata.len() > 32 << 20 { continue; }
        let Ok(bytes) = std::fs::read(path) else { continue };
        let size = wanted.size.unwrap_or(FONT).clamp(FONT_MIN, FONT_MAX);
        if let Some(cell_width) = font::cell_width(&bytes, size) {
            return Some(TerminalFont { bytes, size, cell_width });
        }
    }
    None
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
fn load_terminal_font() -> Option<TerminalFont> {
    None
}

fn install_terminal_font(ctx: &egui::Context) {
    if let Some(f) = terminal_font() {
        ctx.add_font(egui::epaint::text::FontInsert::new(
            "terminal",
            egui::FontData::from_owned(f.bytes.clone()),
            vec![egui::epaint::text::InsertFontFamily { family: egui::FontFamily::Monospace, priority: egui::epaint::text::FontPriority::Highest }],
        ));
    }
}

/// The bundled icons, ahead of egui's own fonts (its icon font uses the same Private Use Area) and behind the
/// terminal's, installed after it: a Nerd Font set as the popup's font draws them itself.
fn install_icon_font(ctx: &egui::Context) {
    ctx.add_font(egui::epaint::text::FontInsert::new(
        "nerd-symbols",
        egui::FontData::from_static(goh_popup::icons::FONT),
        vec![egui::epaint::text::InsertFontFamily { family: egui::FontFamily::Monospace, priority: egui::epaint::text::FontPriority::Highest }],
    ));
}

/// Opt-in (`popup.ownPermission` in the config, `GOH_POPUP_OWN_PERMISSION=on`): run the popup as its own
/// "responsible" process, so macOS asks for the Accessibility permission once, for Goh (this app), instead of once per
/// terminal app. A child of the shell is attributed to the terminal that runs it; a process spawned with
/// responsibility disclaimed answers for itself.
/// The disclaim call is private API (Chromium and LLDB use it); without it the popup runs as before. This process
/// stays as the one the adapter knows (its pid, its stdin and stdout are shared), waits, and exits as the child does.
/// macOS ties the permission to the code signature: the release packages sign Goh.app with one certificate
/// (scripts/package.sh) so it survives updates; an ad hoc signed build is a new program after each rebuild.
#[cfg(target_os = "macos")]
fn run_as_own_responsible_process() {
    use std::ffi::{CString, OsString};
    use std::os::unix::ffi::OsStrExt;
    const MARK: &str = "GOH_POPUP_RESPONSIBLE";
    if std::env::var_os("GOH_POPUP_OWN_PERMISSION").is_none_or(|v| v != "on") || std::env::var_os(MARK).is_some() {
        return;
    }
    let cstr = |s: &std::ffi::OsStr| CString::new(s.as_bytes()).ok();
    let Some(exe) = std::env::current_exe().ok().and_then(|p| cstr(p.as_os_str())) else { return };
    let Some(args) = std::env::args_os().map(|a| cstr(&a)).collect::<Option<Vec<_>>>() else { return };
    let mut vars: Vec<OsString> = std::env::vars_os()
        .filter(|(k, _)| k != MARK)
        .map(|(mut k, v)| {
            k.push("=");
            k.push(v);
            k
        })
        .collect();
    vars.push(format!("{MARK}=1").into());
    let Some(env) = vars.iter().map(|e| cstr(e)).collect::<Option<Vec<CString>>>() else { return };
    let ptrs = |v: &[CString]| v.iter().map(|s| s.as_ptr().cast_mut()).chain(std::iter::once(std::ptr::null_mut())).collect::<Vec<_>>();
    let (argv, envp) = (ptrs(&args), ptrs(&env));
    // SAFETY: the symbol, when present, has this signature (<spawn_private.h>). `attr` is initialised before use
    // and destroyed after; every pointer handed to posix_spawn outlives the call and the arrays end in null.
    let pid = unsafe {
        let sym = libc::dlsym(libc::RTLD_DEFAULT, c"responsibility_spawnattrs_setdisclaim".as_ptr());
        if sym.is_null() {
            return;
        }
        let disclaim: unsafe extern "C" fn(*mut libc::posix_spawnattr_t, bool) -> libc::c_int = std::mem::transmute(sym);
        let mut attr: libc::posix_spawnattr_t = std::ptr::null_mut();
        if libc::posix_spawnattr_init(&mut attr) != 0 {
            return;
        }
        let mut pid = 0;
        let spawned = disclaim(&mut attr, true) == 0 && libc::posix_spawn(&mut pid, exe.as_ptr(), std::ptr::null(), &attr, argv.as_ptr(), envp.as_ptr()) == 0;
        libc::posix_spawnattr_destroy(&mut attr);
        if !spawned {
            return;
        }
        pid
    };
    let mut status = 0;
    // SAFETY: waits for our own child; `status` is a valid out pointer.
    while unsafe { libc::waitpid(pid, &mut status, 0) } == -1 {
        if std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
            std::process::exit(1);
        }
    }
    let code = if libc::WIFEXITED(status) { libc::WEXITSTATUS(status) } else if libc::WIFSIGNALED(status) { 128 + libc::WTERMSIG(status) } else { 1 };
    std::process::exit(code)
}

/// In the popup that answers for itself: ask macOS to list it under Accessibility (with its prompt) while it
/// is not allowed yet. The terminal's own permission no longer counts for it.
#[cfg(target_os = "macos")]
fn ask_for_own_permission() {
    if std::env::var_os("GOH_POPUP_RESPONSIBLE").is_none() {
        return;
    }
    // Just after it starts, a process that answers for itself can be reported untrusted for a moment although it is
    // allowed; asking then would show macOS's prompt for nothing. Ask only if it stays untrusted for about a second.
    for _ in 0..5 {
        if goh_anchor::accessibility_trusted() != Some(false) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    goh_anchor::request_accessibility();
}

fn main() -> eframe::Result {
    #[cfg(target_os = "macos")]
    {
        run_as_own_responsible_process();
        ask_for_own_permission();
    }
    if std::env::args().any(|a| a == "--probe") {
        // Run from the terminal you want to test; the delay leaves time to focus it again if needed.
        std::thread::sleep(std::time::Duration::from_secs(2));
        goh_anchor::probe().iter().for_each(|l| println!("{l}"));
        return Ok(());
    }
    if std::env::args().any(|a| a == "--resolve") {
        std::process::exit(resolve_only());
    }
    let screenshot = std::env::args().skip_while(|a| a != "--screenshot").nth(1).map(PathBuf::from);

    // A popup must never become the active app or take clicks: the terminal keeps focus.
    let viewport = egui::ViewportBuilder::default()
        .with_decorations(false)
        .with_transparent(true)
        .with_always_on_top()
        .with_taskbar(false)
        .with_active(false)
        .with_visible(false)
        .with_mouse_passthrough(true)
        .with_resizable(false)
        .with_inner_size([WIDTH_PLACEHOLDER, 100.0]);
    #[allow(unused_mut)]
    let mut options = eframe::NativeOptions {
        viewport,
        #[cfg(target_os = "macos")]
        event_loop_builder: Some(Box::new(|b| {
            use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
            // winit activates the app (stealing focus) at launch unless told not to.
            b.with_activation_policy(ActivationPolicy::Accessory).with_activate_ignoring_other_apps(false);
        })),
        ..Default::default()
    };

    #[cfg(target_os = "linux")]
    {
        if !goh_popup::platform::focus_safe() {
            // Answer frames without opening an unpositionable Wayland top-level window.
            for line in std::io::stdin().lock().lines().map_while(Result::ok) {
                match serde_json::from_str::<Frame>(&line) {
                    Ok(Frame::Quit) => break,
                    Ok(Frame::Show(_)) => println!("{}", serde_json::json!({"type":"decision", "display":"inline", "reason":"native Wayland popup surface provider unavailable"})),
                    _ => {}
                }
            }
            return Ok(());
        }
        goh_popup::platform::x11::configure(&mut options);
    }

    eframe::run_native(
        "goh-popup",
        options,
        Box::new(move |cc| {
            let (tx, frames) = channel();
            let ctx = cc.egui_ctx.clone();
            install_icon_font(&cc.egui_ctx);
            install_terminal_font(&cc.egui_ctx);
            #[cfg(target_os = "linux")]
            cc.egui_ctx.set_zoom_factor(1.0);
            std::thread::spawn(move || {
                for line in std::io::stdin().lock().lines().map_while(Result::ok) {
                    // Windows PowerShell starts what it writes to a program with a byte-order mark.
                    match serde_json::from_str::<Frame>(line.trim_start_matches('\u{feff}')) {
                        Ok(f) => {
                            let quit = matches!(f, Frame::Quit);
                            if tx.send(f).is_err() || quit {
                                break;
                            }
                            ctx.request_repaint();
                        }
                        Err(e) => eprintln!("goh-popup: ignoring malformed frame: {e}"),
                    }
                }
                // stdin closed: the adapter is gone, so the popup goes too.
                let _ = tx.send(Frame::Quit);
                ctx.request_repaint();
            });
            let (shot_tx, shot_rx) = channel();
            Ok(Box::new(App {
                #[cfg(target_os = "macos")]
                scroll: scroll::Monitor::new(cc.egui_ctx.clone()),
                #[cfg(windows)]
                window: goh_popup::platform::windows::Window::new(cc),
                frames, shown: None, last: None, owner: None, visible: false, at: None, origin: None, following: false, last_tick: Instant::now(), drawn: 0, screenshot, shot_rx, shot_tx, shot_requested: false }))
        }),
    )
}

const WIDTH_PLACEHOLDER: f32 = model::WIDTH_MIN;
