---
id: powershell-adapter
title: PowerShell: menus as you type
status: experimental
since: unreleased
updated: 2026-12-08
area: shells
shells: [pwsh]
platforms: [macos, linux, windows]
settings: [display.live, display.mode, display.enterRuns, display.inlineStyle, privacy.recordCommands, updates.check]
commands: [goh init pwsh, goh setup, goh-status, goh-unload, goh-theme-refresh]
env: [GOH_LIVE, GOH_LIVE_MIN, GOH_DISPLAY, GOH_LIMIT, GOH_ENTER_RUNS, GOH_INLINE_STYLE, GOH_POPUP]
files: [~/.cache/goh/powershell/]
---

# PowerShell: menus as you type

On Windows, PowerShell works as [zsh](zsh-adapter.md) does: the menu opens and follows what you type, in the popup at
the cursor or in a box under the line. Windows PowerShell 5.1 and PowerShell 7. On macOS and Linux, PowerShell has Tab
completion and PSReadLine's suggestion list. [install](install.md) sets up `$PROFILE` on Windows; elsewhere
`goh setup --shell pwsh --rc $PROFILE`.

## Behaviour

### The menu (Windows)

- As you type (`display.live`, on) the menu opens or updates, and closes when nothing matches. With it off, Tab opens it;
  a single match is then taken at once.
- It is drawn by the [popup](popup.md) in a Windows Terminal pane, else as a framed box under the line (VS Code's
  terminal, the old console, `GOH_DISPLAY=inline`). `display.inlineStyle: "flat"` draws plain rows.
- ↑↓ and Shift+Tab move, wrapping; Tab takes the highlighted item; Esc closes. → takes it too, except on a folder.
- Folders open as a tree: → on a folder shows its entries under it, ← goes back. On a top-level row ← closes the menu
  and moves the cursor.
- Enter takes the highlighted item after you moved, or the only one, and runs the line; an option that wants a value, or
  a folder, is only inserted. A word that already names a file or folder is run as typed, as is the line with several
  untouched candidates. `display.enterRuns: false` makes Enter only insert.
- A program still answering (a slow Docker, a cluster) adds its values when they arrive.
- With `privacy.recordCommands`: successful lines are recorded, started lines are finished from your history (PSReadLine's
  too), and ↑ at an empty prompt opens that history as a menu (see [history-suggestions](history-suggestions.md)).
- Your aliases for programs (`Set-Alias g git`) complete as the program. PowerShell's own aliases are left alone, so
  `ls`, `cd`, `rm` and `kill` get goh's specs.
- Paths are written the PowerShell way: `\` separates folders and a backtick escapes spaces and other special
  characters.
- Keys you bound to a script of your own stay yours. With no menu open, every key does what it did before.
- `goh-status` prints each layer's state, `goh-unload` gives the keys and the prompt back, `goh-theme-refresh` asks the
  terminal's colours again. goh wraps your `prompt` function (your own prompt still draws it).
- With `updates.check`, a newer release is announced once, at the first prompt.

### PSReadLine suggestions (PowerShell 7.2+ with PSReadLine 2.2.2+)

- goh adds `Plugin` to PSReadLine's prediction source (`None` becomes `Plugin`, `History` becomes
  `HistoryAndPlugin`). On Windows the best line shows as ghost text, which → takes; elsewhere the list view shows
  goh's suggestions, marked `[goh]`, next to your history. F2 switches views.
- A suggestion whose text holds a control character (an escape sequence, a newline) is dropped, and control characters in
  a tooltip show as spaces: what the daemon sends is checked, as in the other shells.
- `display.live: false` (`GOH_LIVE=off`) turns this off: nothing is compiled or loaded.
- The first load compiles a small predictor into `~/.cache/goh/powershell/` (or `$XDG_CACHE_HOME/goh/powershell/`;
  a few seconds, again only when the predictor itself changes). A broken cached file is rebuilt.
- goh starts its daemon at shell start when the daemon's socket is missing (on Windows the socket is in
  `%USERPROFILE%\.local\state\goh\`).

## Limits

- Windows PowerShell 5.1 has no ghost text (its PSReadLine cannot take a predictor). The next-command prediction
  (`display.predict`) is zsh only.
- Letters typed through an input method do not refresh the menu until the next ASCII key or Tab.
- The box has no Nerd Font icons, and wide characters (CJK, emoji) can skew its border.
- macOS and Linux: Tab completion and PSReadLine's list only, no popup or box.
- A suggestion that takes longer than PSReadLine's 20 ms is not shown.
- Tried on Windows PowerShell 5.1, the popup also by a person in Windows Terminal; the ghost text of PowerShell 7 on
  Windows has not been checked.

## Changes

- unreleased: Windows: the menu opens as you type, drawn by the popup or as a box under the line, with the folder tree,
  the history menu, command recording and your aliases.
- unreleased: Windows: goh runs natively (no WSL needed).
- unreleased: first release.
- unreleased: suggestions containing control characters are dropped and tooltips are cleaned, as in the other shells.
