<p align="center">
  <img src="packaging/macos/Goh.svg" width="112" alt="">
</p>

<h1 align="center">goh</h1>

<p align="center">
  <b>Fig-style autocomplete for the terminal you already use.</b><br>
  Subcommands, flags, branches and files with descriptions, as you type. Local, no account, open source.
</p>

<p align="center">
  <a href="https://github.com/caophuoclong/goh/releases"><img src="https://img.shields.io/github/v/release/caophuoclong/goh" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT License"></a>
  <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Linux%20%7C%20Windows-lightgrey" alt="macOS, Linux and Windows">
</p>

<p align="center">
  <img src="docs/media/features.gif" width="1100" alt="Real zsh session: live git suggestions, arrow keys and Tab selecting a branch, Docker flags, a red force-push warning, and checkout typo correction">
</p>

## Why goh

- **Suggestions as you type.** Subcommands, flags, arguments and paths, each with a description. 191 commands are
  bundled, and any other one gets a spec from its own `--help`.
- **It knows your project and your machine.** Git branches, `package.json` scripts, Makefile targets, compose
  services, Docker volumes, tmux sessions, systemd units and running processes.
- **Pick it and go.** Tab inserts the suggestion; Enter on the one you moved to inserts it and runs the line.
- **A warning before the damage.** `git push --force` shows `⚠ overwrites the remote branch`, and `kubectl delete`
  says which context it acts on.
- **Forgives slips.** `git chekcout` still finds `checkout`.
- **Works in your shell and terminal.** zsh on macOS and Linux, PowerShell on Windows, plus bash and Nushell, in your
  terminal's own colours. In zsh and PowerShell the menu is a popup at the cursor where the terminal allows it, and a
  framed box everywhere else.
- **Stays on your machine.** No account, no cloud. Command text never leaves your computer, and history
  suggestions are opt-in, with secrets shown as `****`.

goh is a from-scratch rebuild of [Fig](https://fig.io), the terminal autocomplete that showed suggestions right where
you type. It reproduces what Fig was useful for, not its branding, and has no dependency on Amazon Q CLI.

## Get started

**macOS and Linux**, in your terminal:

```bash
curl -fsSL https://raw.githubusercontent.com/caophuoclong/goh/main/install.sh | sh
```

**Windows**, in PowerShell:

```powershell
irm https://raw.githubusercontent.com/caophuoclong/goh/main/install.ps1 | iex
```

Open a new terminal and type `git ch`. Details for each system are in [Install](#install), and the keys in
[Using goh](#using-goh).

## See it in a real terminal

The demo above runs goh's zsh adapter and daemon, drawing the menu inline. It shows live filtering, ↑↓ and Tab
selection, branches read from a real Git repo, Docker flags, the `git push --force` warning, `git chekcout`
correction and expandable folders. The force-push line is cleared without running it.

Project scripts, Makefile targets, snippet expansion and opt-in history suggestions (with secrets masked):

![goh reading project scripts, expanding a snippet and suggesting private demo history](docs/media/demo.gif)

Regenerate both with `scripts/record-demo.sh`. The [main tape](docs/media/demo.tape),
[project and history tape](docs/media/tour.tape) and
[setup and verification details](docs/media/README.md) are checked in; the script creates and removes its own
private demo environment.

## Where the menu appears

| Where | How the menu is drawn | Needs |
|---|---|---|
| zsh in iTerm2, Terminal.app, VS Code, the Claude app (macOS) | a popup at the cursor, in the terminal's font and colours | the Accessibility permission (`goh doctor --fix`) |
| zsh in Linux X11 / XWayland terminals that expose AT-SPI | a popup at the cursor | `libxkbcommon-x11`, EGL/OpenGL |
| zsh in Ghostty, Kitty, WezTerm, or any terminal where the cursor cannot be located | a floating framed box under the word, drawn by the shell | nothing |
| zsh in tmux, screen, native Wayland | the floating framed box | nothing |
| zsh over ssh | the popup on the machine you connected from (`goh ssh`), else the floating box | goh on the machine you connect from, and on the host (`goh ssh` offers a copy) |
| bash with ble.sh | ble.sh's menu with descriptions, opening as you type | bash 4+ and ble.sh |
| PowerShell in Windows Terminal (5.1 and 7) | a popup at the cursor, as you type | Windows 10 1803+ |
| PowerShell in other Windows consoles | a framed box under the line, as you type | Windows 10 1803+ |
| PowerShell 7.2+ on macOS and Linux | PSReadLine's prediction list, as you type | PSReadLine 2.2.2+ |
| Nushell | a bordered menu that opens at each new word | the `goh-ui` line in `config.nu` after `source goh.nu` |
| bash without ble.sh, fish, elvish, xonsh | the shell's own completion list on Tab, filled by goh | nothing |

`display.inlineStyle: "flat"` replaces the box with plain rows, which screen readers read more easily. `display.icons: "nerd"` draws command logos and file-type icons in it, for a terminal set to a
Nerd Font Mono.

## Features in detail

- Suggests subcommands, flags, arguments and paths as you type, with descriptions.
- Is driven by declarative JSON completion specs (191 bundled: `git`, `docker`, `npm`, `pnpm`, `cargo`, `kubectl`, `just`, `task`, `brew`, `aws`, `deno`, `gradle`, `flutter`, `jq`, `tmux`, `systemctl`, `pytest`, `ruff`, `podman`, `lsof`, ...; a command with none gets one from its `--help`, see `goh spec gen`).
- Completes the command after `sudo`, `time`, `env`, `xargs`, `watch`, `nohup`, `npx` and `FOO=1` by that command's own spec, skips options you already gave, reads `ls -la` as `-l -a` and offers `-` for the previous branch or directory.
- Shows an overlay popup anchored near the cursor, with an inline fallback where the terminal can't support one.
- Inherits your terminal's colors instead of imposing its own theme.
- Knows your project: git branches, tags, stashes, recent commits, changed files and your `[alias]`es (`git co`),
  `package.json` scripts and `node_modules/.bin`, `pyproject.toml`/`Pipfile` scripts, `deno.json` tasks,
  Makefile/justfile/Taskfile targets, compose services, Cargo bins/examples/features and workspace packages, `$CDPATH`
  folders, kubectl pods and namespaces (asked in the background), `$VARIABLES`.
- Corrects a slip (`git chekcout` finds `checkout`), narrows files by type (`python <TAB>` lists `.py`), flags risky
  options (`⚠ overwrites the remote branch`) and says which kubectl context or Terraform workspace they act on.
- Expands your own snippets (`snippets.json`) and, if you opt in, finishes lines from your history (the three you ran
  most, most recently and in this folder; not a line that did its job once, such as `brew install jq` or
  `git checkout -b fix`), shows the command that usually comes next, and remembers the values you gave an option (see
  [Privacy](#privacy)). The best of those lines is shown as ghost text after the cursor, as zsh-autosuggestions does:
  → takes the whole line, Tab the selected suggestion.
- Enter takes the highlighted suggestion once you have moved in the menu (↑↓), or the only one when the menu shows
  just one, and runs the line; an option that wants its value, or a folder, is only inserted. With several untouched
  suggestions, Enter runs the line as typed. `display.enterRuns: false` makes Enter only insert (a second Enter runs).
- Never executes anything for you: it only inserts the candidate you pick.
- Runs fully local. Command text is not sent over the network (the one optional request is the update check, see [Privacy](#privacy)).

## Speed

Measured on an Apple M4 Pro (macOS 27, zsh 5.9), release build, 2026-11-11:

| What | Median | p95 | Max |
|---|---|---|---|
| zsh adapter, per keystroke, typing at 90 ms/key (1,140 keys) | 12.8 ms | 19.3 ms | 76 ms |
| same, fast typing at 25 ms/key (456 keys) | 7.5 ms | 13.6 ms | 30 ms |
| completion engine alone, per request | 0.01 ms | 0.04 ms | 0.08 ms |
| loading the 191 bundled specs, once at start | 33 ms | | |

The adapter row is the time from a key reaching zsh to the frame being handed to the popup, from
[tools/typing-sim](tools/typing-sim/README.md) over 13 everyday command lines (`git`, `docker`, `npm`, typos); it
does not include the popup drawing on screen. The 76 ms is `docker run `, where goh fetches the list of Docker images.
Reproduce:

```bash
cargo build --release -p goh-daemon
GOH_SIM_BIN=target/release python3 tools/typing-sim/typing_sim.py
cargo run --release -p goh-core --example bench
```

## Privacy

Everything runs locally. Three things are **off unless you turn them on** in `goh config`:

- `privacy.recordCommands`: keeps the successful lines you run in a private file (`~/.local/share/goh/runs`, mode
  0600) to finish a started line, predict the next command at an empty prompt and remember option values. It also
  reads your zsh history (your shell's `$HISTFILE`, else `~/.zsh_history`) for what you ran before, with the same
  filters; that file is only read, never changed. Lines that
  look like they hold a secret (`password`, `token`, `user:pass@host`, long opaque keys) and lines starting with a
  space are never written. `goh forget` deletes it.
- `completion.autoSpecs`: the first time you type a program with no spec, runs `<program> --help` once in the
  background and saves a spec read from it (the same as `goh spec gen`).

- `updates.check`: once a day goh runs `curl` to read the version number of the latest release from GitHub's public
  release page, and prints one line when a shell starts if a newer one exists (`goh update` does the same once,
  whenever you ask). Nothing about you, your machine or your commands is sent beyond what any web request carries
  (your IP address and a `goh/<version>` user agent).

The only other request is the one you answer yes to in `ssh` (below): downloading this version's package for the
host's system from the same release page, once, checked against its `SHA256SUMS`.

Your snippets go in `~/.config/goh/snippets.json`: `[{"name":"gcm","template":"git commit -m \"{{cursor}}\""}]`.

## Install

Pick one. None needs the source, except the last.

| How | Command |
|---|---|
| Install script (macOS, Linux) | `curl -fsSL https://raw.githubusercontent.com/caophuoclong/goh/main/install.sh \| sh` |
| Install script (Windows) | `irm https://raw.githubusercontent.com/caophuoclong/goh/main/install.ps1 \| iex` |
| Homebrew (macOS, Linux) | `brew install caophuoclong/tap/goh && goh setup` |
| By hand | download the package for your system from the [releases](https://github.com/caophuoclong/goh/releases), check it against `SHA256SUMS`, put `bin/*` on your `PATH`, run `goh setup` |
| From source | see [Build from source](#build-from-source) |

Packages exist for macOS (Apple silicon and Intel), Linux (x86-64 and ARM) and Windows (x86-64, also used on ARM). All
include `goh-popup`.

### macOS

```bash
curl -fsSL https://raw.githubusercontent.com/caophuoclong/goh/main/install.sh | sh
```

1. Open a new terminal.
2. Run `goh doctor --fix`. It opens the settings for the Accessibility permission, which the popup needs. Without it
   the menu is drawn as a box inside the terminal.
3. Type `git ch`.

### Linux

The script picks the x86-64 or ARM package by itself:

```bash
curl -fsSL https://raw.githubusercontent.com/caophuoclong/goh/main/install.sh | sh
```

Open a new terminal and type `git ch`. Suggestions work in any terminal; the popup at the cursor needs X11 or
XWayland, a terminal that exports `WINDOWID` and exposes AT-SPI accessibility over D-Bus, and the `libxkbcommon-x11`
and EGL/OpenGL libraries. Native Wayland, tmux and screen use the box inside the terminal. `goh-popup --probe`
explains the choice; see [Linux popup support](docs/linux-popup.md).

### Windows

Needs Windows 10 1803 or newer, and Windows PowerShell 5.1 (built in) or PowerShell 7.

```powershell
irm https://raw.githubusercontent.com/caophuoclong/goh/main/install.ps1 | iex
```

1. Open a new Windows Terminal tab.
2. Type `git ch`. In Windows Terminal the menu is a popup at the cursor; in VS Code's terminal and other consoles it is
   a box under the line.
3. `goh doctor` says what works; `goh-status` says what this PowerShell loaded.

The script puts `goh.exe`, `gohd.exe` and `goh-popup.exe` in `%LOCALAPPDATA%\Programs\goh`, adds that folder to your
user `PATH`, and adds one marked block to your PowerShell profile. It never changes the execution policy: where the
policy would not run a profile (`Restricted`, the Windows default), it says so. Allow your own scripts, then add the
block:

```powershell
Set-ExecutionPolicy -Scope CurrentUser RemoteSigned
```

```powershell
goh setup --shell pwsh --rc $PROFILE
```

If the release has no Windows package, the script builds from source, which needs
[git](https://git-scm.com), [Rust](https://rustup.rs) and the Visual Studio C++ build tools. Options such as
`-Version`, `-NoProfile` or `-Uninstall` need the script as a file:

```powershell
irm https://raw.githubusercontent.com/caophuoclong/goh/main/install.ps1 -OutFile install.ps1
```

```powershell
powershell -ExecutionPolicy Bypass -File .\install.ps1 -Version 1.2.3
```

**zsh in WSL** is the Linux install, run inside WSL. For the popup at the cursor in Windows Terminal, `goh-popup.exe`
must also be on the Windows side: install on Windows as above, or add `-Wsl` to do both at once.

Not on native Windows: `goh ssh`, and the next-command prediction (`display.predict`). Windows PowerShell 5.1 has no
ghost text.

### Update and uninstall

| | macOS, Linux | Windows |
|---|---|---|
| Update | run the install command again (Homebrew: `brew upgrade goh`) | run the install command again |
| A given release | `... \| sh -s -- --version 1.2.3` | `.\install.ps1 -Version 1.2.3` |
| Uninstall | `... \| sh -s -- --uninstall` (Homebrew: `goh setup --uninstall && brew uninstall goh`) | `.\install.ps1 -Uninstall` |

Uninstalling removes the programs and exactly the block goh added. Your specs and settings in `~/.config/goh` stay.
After an update, `goh doctor --fix` restarts a daemon that is still the old version.

### Shell setup

The install scripts do this for you. Homebrew and manual installs do not edit your shell files, so run once, then open
a new terminal:

```bash
goh setup              # adds one marked block to ~/.zshrc, ~/.bashrc or fish's config.fish
goh setup --dry-run    # shows what it would write
goh setup --uninstall  # removes exactly that block
```

By hand instead: `eval "$(goh init zsh)"` in `~/.zshrc` after compinit (bash: `goh init bash`, fish:
`goh init fish | source`).

### Over SSH (zsh)

In a shell with the zsh adapter, `ssh` runs through `goh ssh` (`popup.overSsh` in `goh config` turns that off; your own
`ssh` alias or function always wins), and the remote zsh's menus are drawn here, at the caret of the terminal you typed
it in. One connection does everything, so you sign in once:
- A host with goh uses its own; it needs this version or newer, and its sshd must accept `LC_*` variables (Debian
  and Ubuntu do; the forwarded socket's path travels in `LC_GOH_POPUP`).
- A host whose login shell is zsh and that has no goh is offered a copy, in a highlighted question asked once per
  destination (the answer is kept in `~/.local/share/goh/ssh-hosts`; delete its line to be asked again):
  **k** keeps it in `~/.local/share/goh/ssh/<version>` there, sent once; **s** sends it for this session only, to a
  private folder in `$XDG_RUNTIME_DIR` (or `/tmp`) that is removed with everything goh wrote when you leave (a host
  whose temporary folders may not run programs gets no **s**); **N**, Enter or no answer is plain ssh. Either copy
  is loaded for the session only: your startup files on the host are read as usual and none of them is changed. The
  package is downloaded once for the host's system and kept in `~/.cache/goh/ssh`.
- `ssh host command`, `-N`, `-f` and the like are plain ssh, as are hosts with another login shell (bash only
  completes on Tab). Inside tmux or screen on the host the menu stays inline.

Releases are versioned automatically from commit messages: see [CONTRIBUTING.md](CONTRIBUTING.md) and [RELEASING.md](RELEASING.md).

## Using goh

Just type: the menu opens and narrows as you go. These keys work in zsh (macOS, Linux) and PowerShell (Windows).

| Key, with the menu open | What it does |
|---|---|
| ↑ ↓, Shift+Tab | move the highlight |
| Tab | insert the highlighted suggestion |
| → | insert it; on a folder, open it as a tree |
| ← | go back out of a folder; elsewhere, close the menu and move the cursor |
| Enter | after moving, or with one suggestion: insert it and run the line. Otherwise run the line as typed |
| Esc | close the menu |

bash, fish and Nushell use their own menus and keys; see [Where the menu appears](#where-the-menu-appears).

| Command | What it does |
|---|---|
| `goh config` | open the settings file (`~/.config/goh/config.json`) |
| `goh doctor` | check the installation |
| `goh spec gen <program>` | make a spec for a program goh does not know, from its `--help` |
| `goh forget` | delete the recorded command history |
| `goh update` | check for a newer release |

Some settings worth knowing:

- `privacy.recordCommands: true` finishes lines from your history, and ↑ at an empty prompt lists them (see
  [Privacy](#privacy)).
- `display.live: false` opens the menu only on Tab.
- `display.enterRuns: false` makes Enter only insert.
- `updates.check: true` tells you when a newer release exists.

A change to `display.*` applies to new shells.

## Troubleshooting

```bash
goh doctor            # what works and what does not, with the fix for each
goh-status            # in zsh or PowerShell: what this shell loaded
goh doctor --fix      # start or restart the daemon, open the macOS Accessibility settings
goh doctor --test     # also ask the daemon to complete `git chec` and time the answer
goh doctor --report   # a summary to paste into an issue: versions and checks, your home shown as ~, no command text
goh logs              # the daemon's own log (starts, spec warnings, panics); it never holds what you typed
goh specs --missing   # programs you ran that have no spec (needs privacy.recordCommands)
```

`doctor` says whether this shell loaded the adapter, whether your startup file has the block `goh setup` writes, and
whether the running daemon is the same version as `goh` (an upgrade can leave the old one running: `goh doctor --fix`).
In an iTerm2, Terminal.app or VS Code terminal that lacks the Accessibility permission, the first menu of a zsh
session prints a one-line note instead of silently drawing inline.

macOS gives the permission to the terminal app the popup runs in, so each terminal is allowed on its own. To allow
goh once instead, for every terminal (experimental), set `"popup": { "ownPermission": true }` with `goh config` and open
a new shell: at its first menu macOS asks for **Goh** (the popup) itself. The macOS packages ship it as `Goh.app`, signed
with goh's own certificate, so the permission stays through updates. A build from source keeps it too when it is
signed with that certificate: `./install.sh --from-source` and `scripts/package.sh` use it by themselves when
`../macos-sign/goh-signing.p12` sits beside the checkout (or `GOH_MACOS_SIGN_P12` names it), and after a plain
`cargo build` run `scripts/macos-sign.sh target/debug/goh-popup`. Otherwise it is signed ad hoc and is a new program
to macOS after each rebuild: remove its old **Goh** (or **goh-popup**) entries under Privacy & Security > Accessibility (−) and
allow it again.
`goh doctor` still reports the terminal's own permission.

## Build from source

Needs [Rust](https://rustup.rs); on Windows also the Visual Studio C++ build tools.

To build and install, from a checkout:

```bash
./install.sh --from-source
```

```powershell
powershell -ExecutionPolicy Bypass -File .\install.ps1 -FromSource
```

The first is for macOS and Linux, the second for Windows.

To try it without installing:

```bash
cargo build
export PATH="$PWD/target/debug:$PATH"

# zsh (after compinit)
source adapters/zsh/goh.zsh

# bash (after bash-completion)
source adapters/bash/goh.bash
```

```powershell
cargo build; $env:PATH = "$PWD\target\debug;$env:PATH"; . .\adapters\powershell\goh.ps1
```

`gohd` starts on demand. Put your own specs in `~/.config/goh/specs/`.

See the [zsh](adapters/zsh/README.md) and [bash](adapters/bash/README.md) adapter READMEs for key
bindings and options, and [docs/docs/](docs/docs/00-vision.md) for design and status.

## Layout

| Path | Purpose |
|---|---|
| `crates/goh-core` | Spec model, parser and completion engine, plus the bundled `specs/` |
| `crates/goh-daemon` | `gohd` background daemon and the `goh` client (Unix socket IPC) |
| `crates/goh-popup` | Native overlay popup UI |
| `crates/goh-anchor` | Finds the cursor position for popup placement |
| `crates/goh-theme` | Terminal color detection |
| `crates/goh-shells` | Shell integration helpers |
| `adapters/` | Shell adapters |
| `tools/import-specs` | Imports Fig-style specs into goh's format |
| `docs/` | Vision, PRD, architecture, design system, spike results |

## Status

See [CHANGELOG.md](CHANGELOG.md) for releases. zsh on macOS and Linux is the main target and is tested on a real
pseudo-terminal in CI; bash (with and without ble.sh), fish and Nushell have tests in CI too, and Windows is built,
tested and installed there. The PowerShell predictor test runs wherever pwsh 7.2+ is installed. The PowerShell,
Nushell, elvish and xonsh adapters are experimental, and elvish and xonsh are untested. Each feature's state is in
[docs/features](docs/features/README.md).

```bash
cargo test
```

## License

Free and open source under the [MIT License](LICENSE).
