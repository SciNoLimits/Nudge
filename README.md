# Nudge
Popup autocomplete for bash and zsh on Linux, shown as you type. Written in Rust.

## Install
    sudo apt install ./nudge_2.0.0_amd64.deb && nudge setup   # package
    sh install.sh                                             # from source (needs cargo)

Open a new terminal. To remove: `nudge setup --remove`, then `sudo apt remove nudge`.

## Keys
Tab accepts, Up/Down select, Esc closes, Enter runs what you typed.

## Commands
    nudge theme dark|light|monokai
    nudge config rows 10        # theme icons rows width desc fuzzy
    nudge off / nudge on
    nudge doctor

## Your own completions
`~/.config/nudge/mine.spec`:

    @env = ls ~/envs
    deploy : My tool
     !push prod --tag '|' : Shortcut, cursor lands at |
     push @env : Deploy

Generators run as shell commands under your account, so only use specs you trust.

## How it works
Nudge runs your shell inside a pseudo-terminal, reads the command line from the screen
and draws the popup on top. It opens below the cursor, or above it near the bottom.

## Release
Push a tag such as `v2.0.0`; GitHub Actions builds the `.deb` and attaches it.

## License
Apache-2.0
