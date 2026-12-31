<div align="center">

<img src="docs/assets/nudge-icon.png" alt="Nudge logo" width="96" height="96">

# Nudge

**Popup autocomplete for bash and zsh on Linux, shown as you type.**

Lightweight, local, and written in Rust with only two dependencies (`libc` and `vt100`).

[Website](https://scinolimits.github.io/Nudge/) · [Releases](https://github.com/SciNoLimits/Nudge/releases) · [Report an Issue](https://github.com/SciNoLimits/Nudge/issues) · [Apache-2.0 License](LICENSE)

</div>

---

## Overview

Nudge wraps your existing **bash 4.4+** or **zsh** shell inside a lightweight pseudo-terminal, reads the active command line from the screen, and draws a rounded autocomplete popup right beside your cursor — paired with a side documentation card pulled from built-in specs and `man` pages.

- **Stay in your shell** — keep your existing prompt, aliases, plugins, and history.
- **Opens smartly** — appears below the cursor, or flips above it near the bottom of the terminal.
- **Fuzzy ranking** — matches partial fragments with inline character highlights (toggleable).
- **Side documentation card** — shows descriptions and `man` page details before you hit Enter.
- **100% local & offline** — no telemetry, no background daemons, timeout-guarded generators with local caching.
- **Nerd Font bundled** — installs `SymbolsNerdFontMono-Regular.ttf` automatically during source installs for crisp glyphs and rounded selection caps.

---

## Install

### Build from source (recommended)

Requires Rust / Cargo (`sudo apt install cargo` or [rustup.rs](https://rustup.rs)).

```sh
git clone https://github.com/SciNoLimits/Nudge.git
cd Nudge
sh install.sh
```

`install.sh` builds a stripped LTO release binary, installs it to `~/.local/bin/nudge`, copies the bundled Nerd Font if one isn't already installed, and runs `nudge setup`. Open a new terminal to start.

### Debian / Ubuntu package (`.deb`)

Download the latest `.deb` from [GitHub Releases](https://github.com/SciNoLimits/Nudge/releases), then run:

```sh
sudo apt install ./nudge_*_amd64.deb && nudge setup
```

Open a new terminal to enable Nudge.

### Uninstall

```sh
# If installed from source
sh uninstall.sh

# If installed from .deb
nudge setup --remove && sudo apt remove nudge
```

Your settings in `~/.config/nudge` are preserved.

---

## Keyboard Shortcuts

| Key | Action |
| :--- | :--- |
| <kbd>Tab</kbd> or <kbd>Enter</kbd> | Insert the highlighted suggestion |
| <kbd>↑</kbd> / <kbd>↓</kbd> | Move selection |
| <kbd>Esc</kbd> | Dismiss the popup |
| <kbd>Esc</kbd> then <kbd>Enter</kbd> | Always run the current command |

When what you typed is already complete, pressing <kbd>Enter</kbd> runs the command directly.

---

## Commands & Configuration

```sh
nudge theme dark|light|monokai     # show or change color theme
nudge config                       # print all current settings
nudge config rows 10               # set popup option
nudge off / nudge on               # toggle Nudge in the current shell
nudge setup [--remove]             # add or remove shell integration
nudge doctor                       # verify dependencies and loaded specs
nudge cache clear                  # clear cached generator values
nudge init bash|zsh                # print shell integration script
nudge complete "<line>"            # list suggestions as plain text
nudge version                      # print version
```

### Configuration options (`~/.config/nudge/config`)

| Option | Values | Default | Description |
| :--- | :--- | :--- | :--- |
| `theme` | `dark`, `light`, `monokai` | `dark` | Truecolor palette for the popup and doc card |
| `icons` | `nerd`, `badge`, `ascii`, `none` | `nerd` | Icon style shown beside each suggestion |
| `rows` | `3` – `20` | `8` | Maximum visible rows in the popup |
| `width` | `30` – `120` | `72` | Maximum popup width in columns |
| `desc` | `on`, `off` | `on` | Show descriptions and side documentation card |
| `fuzzy` | `on`, `off` | `on` | Enable fuzzy matching and inline match highlights |

---

## Built-in Specs (45 Commands)

Ten modular `.spec` files are compiled straight into the binary via [`build.rs`](build.rs) — no runtime spec lookups required. Commands without a built-in spec fall back to local paths, environment variables, and system `man` pages.

| Category | Spec File | Commands |
| :--- | :--- | :--- |
| **Git & GitHub** | `git.spec`, `github.spec` | `git`, `gh` |
| **Containers & Cloud** | `docker.spec`, `system.spec` | `docker`, `kubectl` |
| **Rust** | `rust.spec` | `cargo`, `rustup` |
| **Python** | `python.spec` | `uv`, `pytest`, `ruff` |
| **ROS 2** | `ros2.spec` | `ros2`, `colcon` |
| **Dev Tools** | `dev.spec`, `nudge.spec` | `npm`, `conda`, `cmake`, `code`, `nudge` |
| **System & Networking** | `system.spec` | `systemctl`, `journalctl`, `tmux`, `ip`, `ss`, `curl`, `wget` |
| **Coreutils** | `coreutils.spec` | `ls`, `cp`, `mv`, `rm`, `ln`, `cat`, `less`, `head`, `tail`, `grep`, `find`, `sed`, `awk`, `sort`, `uniq`, `wc`, `tar`, `chmod`, `df`, `du`, `free`, `ps` |

---

## Custom Completions

Add your own commands in `~/.config/nudge/mine.spec`:

```text
@env = ls ~/envs

deploy : My tool
 !push prod --tag '|' : Shortcut, cursor lands at |
 push @env : Deploy
```

- `@name = <command>` defines a dynamic value generator (cached locally with a timeout).
- Leading spaces define subcommands, flags, and nested arguments.
- `!` defines a snippet shortcut, placing your cursor where `|` appears.
- `:` adds the description shown in the popup and side card.

> **Security note:** Generators run as shell commands under your user account, so only use spec files you trust.

---

## How It Works

1. `nudge setup` adds one `eval "$('/path/to/nudge' init bash|zsh)" # nudge` line to `~/.bashrc` / `~/.zshrc`.
2. Interactive terminals start your shell inside a pseudo-terminal managed by Nudge (`src/term.rs`).
3. Screen state is tracked with [`vt100`](https://crates.io/crates/vt100); completions and `man` fallbacks are computed in `src/engine.rs`.
4. The popup and side documentation card are rendered with truecolor ANSI sequences in `src/ui.rs`.
5. If Nudge ever exits abnormally (codes `222` or `101`), your shell falls back cleanly to a plain session.

---

## Project Layout

```text
src/
  main.rs     CLI entry point, setup, doctor, config commands
  term.rs     PTY wrapper, keyboard handling, overlay rendering
  engine.rs   Spec parser, fuzzy ranking, dynamic cache, man fallback
  ui.rs       Truecolor themes, rounded cards, selection bar, doc card
  config.rs   ~/.config/nudge/config loader and validator
specs/        10 modular command specification files (compiled via build.rs)
shell/        bash 4.4+ and zsh integration hooks
fonts/        Bundled SymbolsNerdFontMono-Regular.ttf
scripts/      Debian package builder (build-deb.sh)
docs/         Static product website for GitHub Pages
```

---

## Releasing

Build a `.deb` locally:

```sh
cargo test && sh scripts/build-deb.sh
```

Push a version tag such as `v1.0.0` and GitHub Actions (`.github/workflows/release.yml`) runs `cargo test`, builds the `.deb`, and attaches it to the release.

---

## License

Licensed under the [Apache License 2.0](LICENSE).
