@theme = printf 'dark\nlight\nmonokai\ntransparent\n'
@icons = printf 'nerd\nbadge\nascii\nnone\n'
@toggle = printf 'on\noff\n'

nudge : Autocomplete settings
 theme @theme : Change colours
 config : Show or set options
  theme @theme : Colour theme
  icons @icons : Icon style (nerd, badge, ascii, none)
  rows,width : Popup size
  desc,fuzzy @toggle : Toggle feature
 on,off : Toggle in this shell
 setup : Enable or remove in your shell
 doctor : Check the setup
 cache : Cache
  clear : Forget cached values
 help,version : Info
