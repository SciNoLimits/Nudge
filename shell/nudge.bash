# Nudge for bash 4.4+: Tab opens the popup
if [[ $- == *i* ]] && (( BASH_VERSINFO[0] * 100 + BASH_VERSINFO[1] >= 404 )); then
  _nudge_menu() {
    local left=${READLINE_LINE:0:READLINE_POINT} right=${READLINE_LINE:READLINE_POINT} new prompt
    prompt=${PS1@P}
    new=$(__BIN__ menu "${prompt##*$'\n'}" "$left") || return
    READLINE_LINE=$new$right
    READLINE_POINT=${#new}
  }
  _nudge_bind() {
    bind -x '"\t": _nudge_menu'
    bind -m vi-insert -x '"\t": _nudge_menu'
  }
  nudge() {
    case $1 in
      off) bind '"\t": complete'; bind -m vi-insert '"\t": complete' ;;
      on) _nudge_bind ;;
      *) __BIN__ "$@" ;;
    esac
  }
  _nudge_bind
fi
