# Nudge
Dropdown completions for bash and zsh on Linux.

    sh install.sh        # remove with: sh uninstall.sh

Needs python3, plus bash 4.4+ or zsh 5.9+. `man` pages supply extra option lists.

| | bash | zsh |
|-|-|-|
| Opens | on Tab | as you type |
| Keys | type to filter, Up/Down, Tab/Enter accept, Esc close | Up/Down, Tab accept, Ctrl-G close |

Enter in the menu only inserts; press Enter again to run.

## Add commands
Create `~/.config/nudge/mine.spec`:

    @env = ls ~/envs
    deploy : My tool
     push @env : Deploy
      -v,--verbose : More output

Generators run as shell commands under your account, so only use specs you trust.

## Troubleshooting
`NUDGE_DEBUG=1 python3 ~/.local/share/nudge/nudge.py "git ch"` shows errors.
zsh-autosuggestions draws in the same area, so disable one of the two.

## Develop
    python3 -m unittest discover tests
