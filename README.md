# Nudge
Fast popup autocomplete for bash 4.4+ and zsh 5.9+ on Linux, written in Rust with no dependencies.

    sh install.sh      # needs cargo: sudo apt install cargo
    sh uninstall.sh

**bash:** Tab opens the popup; type to filter, Up/Down, Tab/Enter accept, Esc close.
**zsh:** the popup follows your typing; Up/Down, Tab accept, Ctrl-G close.

## Commands
    nudge theme light
    nudge config rows 12        # theme icons rows width border desc fuzzy
    nudge off / nudge on
    nudge doctor
    nudge cache clear
    nudge help

## Your own completions
`~/.config/nudge/mine.spec`:

    @env = ls ~/envs
    deploy : My tool
     push @env : Deploy
      -v,--verbose : More output

Generators run as shell commands under your account, so only use specs you trust.
