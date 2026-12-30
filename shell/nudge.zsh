# Nudge for zsh
if [[ -o interactive && -t 0 && -t 1 && $TERM != dumb ]]; then
  if [[ $NUDGE_TTY != "$(tty)" ]]; then
    __BIN__ wrap zsh
    _nudge_rc=$?
    [[ $_nudge_rc == 222 || $_nudge_rc == 101 ]] || exit $_nudge_rc
  else
    _nudge_precmd() {
      (umask 077; command env -0 >| "$NUDGE_ENV") 2>/dev/null
      printf '\e]697;D;%s\a' "$PWD"
      [[ $PROMPT == *'697;S'* ]] || PROMPT+=$'%{\e]697;S\a%}'
    }
    _nudge_preexec() { printf '\e]697;E\a' }
    autoload -Uz add-zsh-hook
    add-zsh-hook precmd _nudge_precmd
    add-zsh-hook preexec _nudge_preexec
    nudge() {
      case $1 in
        on|off) printf '\e]697;%s\a' "$1" ;;
        *) __BIN__ "$@" ;;
      esac
    }
  fi
fi
