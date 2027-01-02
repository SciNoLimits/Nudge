<div align="center">

<img src="docs/assets/nudge-icon.png" alt="Nudge logo" width="96" height="96">

# Nudge

**Fast, lightweight terminal autocomplete and inline documentation for bash, zsh and fish on Linux.**

Fast, local, and built in Rust with minimal dependencies (`libc` and `vt100`).

[Website](https://scinolimits.github.io/Nudge/) · [Releases](https://github.com/SciNoLimits/Nudge/releases) · [Report an Issue](https://github.com/SciNoLimits/Nudge/issues) · [Apache-2.0 License](LICENSE)

</div>

---

## Overview

Nudge wraps your existing **bash 4.4+** or **zsh** session inside a lightweight pseudo-terminal, tracks your active prompt in real time, and renders a rounded autocomplete menu right at your cursor—complete with a side documentation card pulled from built-in specs and `man` pages.

- **Keep your shell setup**: works alongside your existing prompt, aliases, keybindings, and plugins.
- **Smart positioning**: opens below the cursor, or flips above near the bottom edge of the screen.
- **Two-stage `Ctrl+Space`**: force-open completions anywhere on the first press, and toggle rich multi-line `man` documentation on the second.
- **Fuzzy matching**: ranks partial fragments with inline character highlights.
- **100% local & offline**: zero telemetry, no background daemons, and timeout-guarded shell generators with TTL caching.
- **Bundled Nerd Font symbols**: installs `SymbolsNerdFontMono-Regular.ttf` automatically for crisp icons and rounded pill selection bars.

---

## Install

### Ubuntu / Debian (APT Repository Recommended)

```sh
curl -fsSL https://scinolimits.github.io/Nudge/public.key | sudo gpg --dearmor --yes -o /usr/share/keyrings/nudge.gpg
echo "deb [signed-by=/usr/share/keyrings/nudge.gpg] https://scinolimits.github.io/Nudge stable main" | sudo tee /etc/apt/sources.list.d/nudge.list
sudo apt update && sudo apt install nudge
nudge setup
```

Open a new terminal window to start using Nudge. Future updates work with `sudo apt update && sudo apt upgrade`.

### Manual `.deb` Download

Download the latest `.deb` package from [GitHub Releases](https://github.com/SciNoLimits/Nudge/releases) and install it directly:

```sh
sudo apt install ./nudge_*_$(dpkg --print-architecture).deb
nudge setup
```

### Build from Source

Requires Rust / Cargo (`sudo apt install cargo` or [rustup.rs](https://rustup.rs)).

```sh
git clone https://github.com/SciNoLimits/Nudge.git
cd Nudge
sh install.sh
```

`install.sh` builds a release binary in `~/.local/bin/nudge`, installs the required bundled `Symbols Nerd Font Mono` font, refreshes the Fontconfig cache when available, and configures your shell via `nudge setup`.

The bundled font is installed per-user under `${XDG_DATA_HOME:-~/.local/share}/fonts/`.

### Generic Linux Binary

Prebuilt binaries are available for:

- Linux AMD64 (`x86_64`)
- Linux ARM64 (`aarch64`)

Download the appropriate `.tar.gz` archive from [GitHub Releases](https://github.com/SciNoLimits/Nudge/releases).

Extract and install:

```sh
tar -xzf nudge-linux-x86_64.tar.gz

sudo install -Dm755 nudge /usr/local/bin/nudge

FONT_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/fonts"
install -Dm644 fonts/SymbolsNerdFontMono-Regular.ttf \
    "$FONT_DIR/SymbolsNerdFontMono-Regular.ttf"

command -v fc-cache >/dev/null 2>&1 && fc-cache -f "$FONT_DIR" || true

nudge setup
```

For ARM64, download `nudge-linux-aarch64.tar.gz` instead.

The bundled font is installed per-user. Configure your terminal to use `Symbols Nerd Font Mono` for the intended icon rendering.

### Uninstall

```sh
# Installed via APT / .deb
nudge setup --remove && sudo apt remove nudge

# Installed from source
sh uninstall.sh
```

Your personal configuration in `~/.config/nudge` is kept intact.

---

## Keyboard Shortcuts

- <kbd>Ctrl</kbd> + <kbd>Space</kbd>: Open completions manually, or hide or show the side documentation card when already open
- <kbd>Tab</kbd> or <kbd>Enter</kbd>: Accept and insert the highlighted suggestion
- <kbd>↑</kbd> / <kbd>↓</kbd>: Navigate through suggestions
- <kbd>Esc</kbd>: Close the popup
- <kbd>Esc</kbd> then <kbd>Enter</kbd>: Run the current command line directly without accepting a suggestion

When your typed command is already complete, pressing <kbd>Enter</kbd> executes it immediately.

---

## Commands & Configuration

```sh
nudge theme dark|light|monokai|transparent   # show or switch color theme
nudge icons nerd|badge|ascii|none            # show or switch icon style
nudge config                                 # list all active settings
nudge config rows 10                         # update a setting
nudge on / nudge off                         # toggle Nudge in the active shell
nudge setup [--remove]                       # install or remove shell hooks
nudge doctor                                 # inspect dependencies, shell hooks, and specs
nudge learn [--deep] <command>   # build a spec from its --help
nudge forget                     # reset usage ranking
nudge lint <file.spec>...        # check specs before a pull request
nudge cache clear                            # clear cached generator and man-page data
nudge init bash|zsh                          # output shell integration script
nudge complete "<line>"                      # print completions as plain text
nudge version                                # print version
```

### Settings (`~/.config/nudge/config`)

- **`theme`** (`dark`, `light`, `monokai`, `transparent` default: `dark`): Truecolor palette for the popup and documentation card.
- **`icons`** (`nerd`, `badge`, `ascii`, `none` default: `nerd`): Glyph style rendered beside each item.
- **`rows`** (`3`–`20` default: `8`): Maximum visible rows in the popup.
- **`width`** (`30`–`120` default: `72`): Maximum popup width in columns.
- **`desc`** (`on`, `off` default: `on`): Enable descriptions and the side documentation card.
- **`fuzzy`** (`on`, `off` default: `on`): Enable fuzzy matching and inline character highlights.

---

## Built-in Specs (160+ Commands)

Nudge includes modular `.spec` files compiled directly into the binary via
[`build.rs`](build.rs), providing instant startup without loading external
completion files.

| Category | Specifications |
|---|---|
| Version Control | `git`, `github` |
| Containers & Orchestration | `docker`, `helm`, `kubectl` |
| Cloud & Infrastructure | `aws`, `terraform` |
| Networking & DNS | `network`, `dns` |
| Databases | `database-postgres`, `database-mysql`, `database-mongodb`, `database-redis`, `database-sqlite` |
| Languages & Build Tools | `rust`, `python`, `node`, `pnpm`, `build` |
| Robotics & Embedded | `ros2`, `robotics-gazebo`, `robotics-embedded`, `robotics-autopilot`, `robotics-can` |
| Editors | `editors` |
| System & Utilities | `system`, `coreutils`, `nudge` |

Any command without a dedicated specification falls back automatically to file paths, environment variables, and system `man` pages.
 
---

## Custom Completions

Drop your own `.spec` files into `~/.config/nudge/` (for example, `~/.config/nudge/custom.spec`):

```text
@cluster = kubectl config get-contexts -o name

deploy : Deployment helper
 !rollout --env '|' : Snippet shortcut with cursor placed at |
 target @cluster : Select target cluster
```

- `@name = <command>` defines a cached, timeout-guarded dynamic generator.
- Indentation defines nested subcommands, flags, and positional arguments.
- `!` defines a snippet shortcut that places your cursor at `|`.
- `:` sets the short description shown beside the name.
- `> text` (indented under an entry) adds a longer description to the side card.
- `= usage` (indented under an entry) overrides the generated usage line.

> **Security note:** Dynamic generators execute shell commands under your user account. Only install `.spec` files from sources you trust.

---

## Architecture & Project Layout

1. `nudge setup` appends `eval "$('/path/to/nudge' init bash|zsh)" # nudge` to `~/.bashrc` or `~/.zshrc`.
2. Interactive shells run inside a PTY wrapper (`src/term.rs`) that intercepts `Ctrl+Space` and navigation keys.
3. Terminal state is tracked via [`vt100`](https://crates.io/crates/vt100) while `src/engine.rs` ranks specs, caches generators, and parses `man` pages.
4. `src/ui.rs` draws the rounded truecolor overlay and side documentation card.

```text
src/
  main.rs     CLI commands, setup, doctor, and config management
  term.rs     PTY wrapper, keyboard interception, and overlay rendering
  engine.rs   Spec loader, fuzzy ranker, TTL cache, and man-page parser
  ui.rs       Truecolor themes, pill selection bar, and side doc card
  config.rs   ~/.config/nudge/config parser and validator
specs/        Modular command specifications bundled via build.rs
shell/        bash 4.4+ and zsh integration scripts
fonts/        Bundled SymbolsNerdFontMono-Regular.ttf
scripts/      Debian package builder (build-deb.sh)
docs/         GitHub Pages website and signed APT repository
```

---

## Releasing

### Local Build

Build and test locally:

```sh
cargo test
cargo build --release
sh scripts/build-deb.sh
```

### Automated Release

Pushing a version tag (`v*`) triggers [`.github/workflows/release.yml`](.github/workflows/release.yml).

The workflow:

1. Tests the project on AMD64 and ARM64.
2. Builds architecture-specific Debian packages.
3. Creates generic Linux binary archives with the bundled Nerd Font.
4. Generates SHA256 checksums.
5. Publishes all release assets to GitHub Releases.
6. Builds and signs the APT repository metadata.
7. Publishes the updated APT repository to GitHub Pages.

### Release Assets

Each release provides:

| Asset | Architecture |
|---|---|
| `.deb` | AMD64 |
| `.deb` | ARM64 |
| `.tar.gz` | x86_64 |
| `.tar.gz` | aarch64 |
| `SHA256SUMS` | Checksums |

---

## License

Licensed under the [Apache License 2.0](LICENSE).
