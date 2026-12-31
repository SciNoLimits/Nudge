@theme = printf 'dark\nlight\nmonokai\ntransparent\n'
@icons = printf 'nerd\nbadge\nascii\nnone\n'
@toggle = printf 'on\noff\n'

nudge : Autocomplete settings
 > Configure theme, icon style, popup dimensions, fuzzy matching, and diagnostics.
 = nudge theme|config|doctor
 theme @theme : Change colours
  > Switch Nudge's truecolor popup palette between dark, light, monokai, and transparent.
  = nudge theme dark|light|monokai|transparent
 config : Show or set options
  > Tune theme, icons (nerd, badge, ascii, none), rows (3–20), width (30–120), desc, and fuzzy.
  = nudge config <option> <value>
  theme @theme : Colour theme
  icons @icons : Icon style (nerd, badge, ascii, none)
  rows,width : Popup size
  desc,fuzzy @toggle : Toggle feature
 doctor : Check the setup
  > Reports installed specs, config location, and system dependencies (man, timeout).
  = nudge doctor
 setup : Enable or remove in your shell
  > Writes or removes the single shell integration line in ~/.bashrc and ~/.zshrc.
  = nudge setup [--remove]
 on : Toggle in this shell
  > Re-enable the popup overlay in the current interactive terminal session.
  = nudge on
 off : Toggle in this shell
  > Pause Nudge temporarily in this shell without restarting your terminal.
  = nudge off
 cache : Cache
  > Clear cached generator outputs stored locally under your cache directory.
  = nudge cache clear
  clear : Forget cached values
 help,version : Info
