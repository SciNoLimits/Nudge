# Nudge for bash 4.4+
if [[ $- == *i* && -t 0 && -t 1 && $TERM != dumb ]] && (( BASH_VERSINFO[0] * 100 + BASH_VERSINFO[1] >= 404 )); then
  if [[ $NUDGE_TTY != "$(tty)" ]]; then
    __BIN__ wrap bash
    _nudge_rc=$?
    # 222: could not start, 101: crashed. Stay in a plain shell then.
    [[ $_nudge_rc == 222 || $_nudge_rc == 101 ]] || exit $_nudge_rc
  else
    _nudge_prompt() {
      (umask 077; command env -0 >| "$NUDGE_ENV") 2>/dev/null
      printf '\e]697;D;%s\a' "$PWD"
      [[ $PS1 == *'697;S'* ]] || PS1+='\[\e]697;S\a\]'
    }
    PROMPT_COMMAND="${PROMPT_COMMAND:+${PROMPT_COMMAND%;}$'\n'}_nudge_prompt"
    PS0+='\e]697;E\a'
    nudge() {
      case $1 in
        on|off) printf '\e]697;%s\a' "$1" ;;
        *) __BIN__ "$@" ;;
      esac
    }
  fi
fi
