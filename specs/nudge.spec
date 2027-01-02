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

 icons @icons : Change icon style
  > Choose how suggestion icons are drawn.
  = nudge icons <style>
  nerd : Nerd Font glyphs
  badge : Unicode symbols
  ascii : Plain text
  none : Hide icons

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

 learn @commands : Build a spec from --help
  > Run a program's --help and save its commands and flags as a spec. Only use it on programs you trust.
  = nudge learn [--deep] <command>...
  --deep : Also read each subcommand's flags

 forget : Reset usage ranking
  > Delete the record of accepted suggestions, so lists return to spec order.
  = nudge forget

 lint @files : Check spec files
  > Report mistakes in specs, such as bad indentation or missing generators.
  = nudge lint <file.spec>...

 cache : Manage completion cache
  > Manage locally cached dynamic generator outputs.
  = nudge cache <command>
  clear : Clear cached generator outputs

 init : Print shell integration
  > Print the script that hooks Nudge into a shell. `nudge setup` adds it for you.
  = nudge init <shell>
  bash : Bash integration
  zsh : Zsh integration
  fish : Fish integration

 complete @none : List suggestions as text
  > Print the suggestions for a command line, which helps when testing a spec.
  = nudge complete "<line>"

 help : Show help
 version : Show version