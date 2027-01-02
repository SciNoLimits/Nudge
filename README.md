<div align="center">

<img src="docs/assets/nudge-icon.png" alt="Nudge logo" width="96" height="96">

# Nudge

**Fast, context-aware terminal autocomplete for Bash, Zsh, and Fish.**

[Website](https://scinolimits.github.io/Nudge/) ·
[Releases](https://github.com/SciNoLimits/Nudge/releases) ·
[crates.io](https://crates.io/crates/nudge-autocomplete) ·
[Report an Issue](https://github.com/SciNoLimits/Nudge/issues)

</div>

GitHub Release: [![GitHub Release Downloads](https://img.shields.io/github/downloads/SciNoLimits/Nudge/total)](https://github.com/SciNoLimits/Nudge/releases)
Crates.io Release: [![Crates.io Downloads](https://img.shields.io/crates/d/nudge-autocomplete)](https://crates.io/crates/nudge-autocomplete)


Nudge runs a lightweight pseudo-terminal beside your normal shell prompt and opens a
rounded completion menu at the cursor. Suggestions are ranked from bundled specs,
usage history, shell paths, environment variables, dynamic generators, file paths,
and system manual pages. It is written in Rust and keeps completion work local.



https://github.com/user-attachments/assets/54689f83-c3f2-48b5-b16e-b806a3db9fc5



## Highlights

- **Bash 4.4+, Zsh, and Fish 3.4+** shell integration
- **Linux and macOS** binaries, plus Debian and macOS packages
- **33 bundled spec files** covering Git, Docker, Kubernetes tools, cloud CLIs,
  databases, programming tools, ROS 2, and more
- **Context-aware completion** for commands, subcommands, flags, values, branches,
  files, directories, and environment variables
- **Fuzzy matching** with character highlighting
- **Usage ranking** that remembers accepted spec suggestions
- **Inline documentation** from bundled specs and `man` pages
- **Danger warnings** for destructive commands such as `git push --force`,
  `git reset --hard`, `rm -rf`, and `terraform destroy`
- **Dynamic spec generators** with command timeouts and local caching
- **Custom specs** in `~/.config/nudge`
- **Local-only operation** with no telemetry or background service
- **Nerd Font icons** and four truecolor themes

## Installation

### Ubuntu / Debian

The signed APT repository is recommended:

```sh
curl -fsSL https://scinolimits.github.io/Nudge/public.key |
  sudo gpg --dearmor --yes -o /usr/share/keyrings/nudge.gpg

echo "deb [signed-by=/usr/share/keyrings/nudge.gpg] https://scinolimits.github.io/Nudge stable main" |
  sudo tee /etc/apt/sources.list.d/nudge.list

sudo apt update
sudo apt install nudge
nudge setup
```

Updates are installed normally with:

```sh
sudo apt update
sudo apt upgrade
```

### macOS

Install the released macOS package or install through a Homebrew tap:

```sh
brew install scinolimits/tap/nudge
nudge setup
```

The macOS `.pkg` and generic release archive are available from
[GitHub Releases](https://github.com/SciNoLimits/Nudge/releases).

The release package installs the bundled Nerd Font. macOS users installing the
generic archive can copy the font manually:

```sh
cp fonts/SymbolsNerdFontMono-Regular.ttf ~/Library/Fonts/
nudge setup
```

### Install with Cargo

```sh
cargo install nudge-autocomplete
nudge setup
```

Cargo installs the `nudge` binary. The bundled font is not installed by Cargo;
copy [`fonts/SymbolsNerdFontMono-Regular.ttf`](fonts/SymbolsNerdFontMono-Regular.ttf)
to your system's font directory when needed.

### Download a Release

Prebuilt generic archives are published for:

- Linux: AMD64 (`x86_64`) and ARM64 (`aarch64`)
- macOS: ARM64 (`aarch64`) and Intel (`x86_64`)

Each release also provides Debian `.deb` packages, macOS `.pkg` packages,
`SHA256SUMS`, and a bundled `SymbolsNerdFontMono-Regular.ttf`.

Example Linux installation:

```sh
tar -xzf nudge-linux-x86_64.tar.gz
sudo install -Dm755 nudge /usr/local/bin/nudge

FONT_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/fonts"
install -Dm644 fonts/SymbolsNerdFontMono-Regular.ttf \
  "$FONT_DIR/SymbolsNerdFontMono-Regular.ttf"

command -v fc-cache >/dev/null 2>&1 && fc-cache -f "$FONT_DIR" || true
nudge setup
```

Replace the archive and architecture name for other platforms.

### Build from Source

Requirements:

- Rust and Cargo
- A supported shell
- Unix utilities such as `install` and `fc-cache`

```sh
git clone https://github.com/SciNoLimits/Nudge.git
cd Nudge
sh install.sh
```

`install.sh` builds the release binary, installs it under `~/.local/bin/nudge`,
installs the bundled Nerd Font under
`${XDG_DATA_HOME:-~/.local/share}/fonts`, refreshes Fontconfig when available,
and runs `nudge setup`.

Open a new terminal after installation. Make sure `~/.local/bin` is in `PATH`.

## Shell Integration

Nudge wraps an interactive shell in a pseudo-terminal and remains compatible with
the shell's existing prompt, aliases, keybindings, plugins, and configuration.

`nudge setup` adds integration to available Bash and Zsh startup files and to
Fish's `config.fish`. Run `nudge setup --remove` to remove only the Nudge hook.

You can inspect or update the integration directly:

```sh
nudge init bash
nudge init zsh
nudge init fish
nudge doctor
```

## Keyboard Controls

| Key | Action |
|---|---|
| <kbd>Ctrl</kbd> + <kbd>Space</kbd> | Open completions; press again to toggle the documentation card |
| <kbd>Tab</kbd> | Accept the highlighted suggestion |
| <kbd>Enter</kbd> | Accept a suggestion when appropriate, otherwise execute the command |
| <kbd>↑</kbd> / <kbd>↓</kbd> | Move through suggestions |
| <kbd>Esc</kbd> | Close the popup |
| <kbd>Esc</kbd> then <kbd>Enter</kbd> | Execute the current command line without accepting a suggestion |

The popup is positioned below the cursor and flips above the prompt near the bottom
of the terminal. It is also placed beside the documentation card when the terminal
is wide enough.

## Commands

```text
nudge                        Show command help
nudge version                Print version information
nudge help                   Print command help

nudge theme [name]           Show or set dark, light, monokai, or transparent
nudge icons [style]          Show or set nerd, badge, ascii, or none
nudge config                 List active settings
nudge config <key>           Read one setting
nudge config <key> <value>   Update one setting

nudge on                     Enable Nudge in the active shell
nudge off                    Pause Nudge in the active shell
nudge setup [--remove]       Install or remove shell integration
nudge doctor                 Check shell setup, dependencies, and spec coverage

nudge learn [--deep] <cmd>... Build a spec from a command's --help output
nudge forget                  Reset accepted-suggestion usage ranking
nudge lint <file.spec>...     Validate one or more spec files
nudge cache clear             Clear generator and man-page cache data

nudge init bash|zsh|fish      Print the integration script for a shell
nudge complete "<line>"       Print plain-text suggestions for scripting/tests
```

## Configuration

Settings are stored in `~/.config/nudge/config` (or
`${XDG_CONFIG_HOME:-~/.config}/nudge/config`).

| Key | Values | Default | Purpose |
|---|---|---|---|
| `theme` | `dark`, `light`, `monokai`, `transparent` | `transparent` | Popup and documentation palette |
| `icons` | `nerd`, `badge`, `ascii`, `none` | `nerd` | Glyph style |
| `rows` | `3`–`20` | `8` | Maximum visible suggestion rows |
| `width` | `30`–`120` | `72` | Maximum popup width |
| `desc` | `on`, `off` | `on` | Show descriptions and documentation cards |
| `fuzzy` | `on`, `off` | `on` | Enable fuzzy matching |

Examples:

```sh
nudge theme monokai
nudge icons ascii
nudge config rows 12
nudge config width 96
nudge config desc off
nudge config fuzzy off
```

## Bundled Specifications

Nudge bundles 33 modular `.spec` files directly into the binary during the Cargo
build. This keeps startup fast and avoids loading external completion files.

| Category | Specs |
|---|---|
| Version control | `git`, `github` |
| Containers and orchestration | `docker`, `helm`, `kubectl` |
| Cloud and infrastructure | `aws`, `gcloud`, `terraform` |
| Databases | PostgreSQL, MySQL, MongoDB, Redis, and SQLite |
| Networking and DNS | `network`, `dns` |
| Languages and packages | Rust, Python, Node.js, pnpm, Bun, Go, and build tools |
| System utilities | Coreutils, system, editors, tools, and Nudge itself |
| Robotics | ROS 2, Gazebo, embedded, autopilot, and CAN tools |

Commands without a matching spec automatically fall back to executable names,
file paths, directories, environment variables, and `man` options.

## Custom Specifications

Place `.spec` files in `~/.config/nudge/`:

```text
@cluster = kubectl config get-contexts -o name

deploy : Deployment helper
 > Deploy an application to a selected Kubernetes cluster.
 = deploy <cluster> [options]
 target @cluster : Select cluster
 --dry-run : Print the deployment without applying it
 !rollout --env '|' : Snippet shortcut with cursor at |
```

Spec syntax:

- `@name = command` defines a dynamic, timeout-guarded generator
- `command : description` defines a command or subcommand
- `--flag : description` defines a flag
- `argument @generator : description` connects a positional argument to a generator
- `> text` adds long documentation to the side card
- `= usage` overrides the generated usage line
- `!snippet : description` inserts a snippet and moves the cursor to `|`
- Indentation defines parent and child entries

Built-in generator names include `files`, `dirs`, `commands`, `br`, `changed`,
`remote`, package managers, containers, cloud resources, ROS nodes and services,
GitHub resources, and more. Dynamic values are cached locally; `nudge cache clear`
removes them.

> **Security:** Dynamic generators run shell commands as the current user. Only
> use trusted spec files.

Validate specs before sharing or installing them:

```sh
nudge lint specs/*.spec ~/.config/nudge/custom.spec
```

You can also learn a spec from an existing command:

```sh
nudge learn docker
nudge learn --deep kubectl
```

The learned spec is written to `~/.config/nudge/<command>.spec`.

## Local Data and Cache

Nudge stores personal data under standard XDG locations:

```text
~/.config/nudge/config   Settings
~/.config/nudge/*.spec   Custom specifications
~/.config/nudge/usage    Accepted-suggestion ranking
~/.cache/nudge/          Generator and man-page cache
```

Use `nudge forget` to reset usage ranking and `nudge cache clear` to remove cached
dynamic values and manual-page data.

## Plain-Text Completion

`nudge complete` is useful for shell scripting and spec debugging:

```sh
nudge complete "git "
nudge complete "docker compose "
nudge complete "kubectl get "
```

Output is tab-separated with a suggestion and description:

```text
suggestion    description
```

## Uninstall

APT or `.deb`:

```sh
nudge setup --remove
sudo apt remove nudge
```

Source or manual installation:

```sh
sh uninstall.sh
```

The uninstall scripts remove shell integration, the binary, and cached data. Files
under `~/.config/nudge` are kept.

## Development

```sh
cargo test
cargo build --release
nudge lint specs/*.spec
bash -n shell/nudge.bash
zsh -n shell/nudge.zsh
fish --no-execute shell/nudge.fish
```

Build packages locally:

```sh
sh scripts/build-deb.sh
sh scripts/build-pkg.sh
```

Project layout:

```text
src/
  main.rs    CLI commands and setup
  term.rs    Pseudo-terminal wrapper and keyboard handling
  engine.rs  Specs, matching, generators, cache, and man-page parsing
  ui.rs      Themes and terminal rendering
  config.rs  Settings loading and validation
  danger.rs  Destructive-command detection
  learn.rs   Generate specs from --help
  lint.rs    Validate spec files
  usage.rs   Accepted-suggestion ranking

shell/       Bash, Zsh, and Fish integration
specs/       Bundled completion specifications
fonts/       Bundled Symbols Nerd Font Mono
scripts/     Debian and macOS package builders
docs/        Website and signed APT repository
.github/     CI and release workflows
```

The release workflow tests and builds Linux AMD64/ARM64 and macOS AMD64/ARM64.
It publishes `.deb`, `.pkg`, and generic archives to GitHub Releases, updates the
APT repository, updates the Homebrew tap when configured, and can publish the
Rust crate to crates.io.

## License

Licensed under the [Apache License 2.0](LICENSE).
