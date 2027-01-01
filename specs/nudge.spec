@theme = printf 'dark\nlight\nmonokai\ntransparent\n'
@icons = printf 'nerd\nbadge\nascii\nnone\n'
@toggle = printf 'on\noff\n'

nudge : Autocomplete settings
 > Configure themes, icon styles, popup dimensions, fuzzy matching, and diagnostics.
 = nudge <command> [options]

 theme @theme : Change colours
  > Switch Nudge's truecolor popup palette.
  = nudge theme <theme>
  dark : Dark theme
  light : Light theme
  monokai : Monokai theme
  transparent : Transparent theme

 config : Show or set options
  > Configure Nudge appearance and completion behaviour.
  = nudge config <option> <value>
  theme @theme : Colour theme
  icons @icons : Icon style (nerd, badge, ascii, none)
  rows : Popup height (3–20)
  width : Popup width (30–120)
  desc @toggle : Show descriptions
  fuzzy @toggle : Enable fuzzy matching

 doctor : Check installation
  > Report installed specs, configuration location, and system dependencies.
  = nudge doctor

 setup : Configure shell integration
  > Install or remove the integration line in shell configuration files.
  = nudge setup [--remove]
  --remove : Remove shell integration

 on : Enable Nudge
  > Re-enable the popup overlay in the current interactive shell.
  = nudge on

 off : Disable Nudge
  > Temporarily pause Nudge in the current interactive shell.
  = nudge off

 cache : Manage completion cache
  > Manage locally cached dynamic generator outputs.
  = nudge cache <command>
  clear : Clear cached generator outputs

 help : Show help
 version : Show version