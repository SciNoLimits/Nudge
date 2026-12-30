# Nudge for bash 4.4+: press Tab for a filterable dropdown. Source from ~/.bashrc
[[ $- == *i* ]] || return 0
(( BASH_VERSINFO[0] * 100 + BASH_VERSINFO[1] >= 404 )) || return 0
NUDGE_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)

_nudge_menu() {
  local left=${READLINE_LINE:0:READLINE_POINT} right=${READLINE_LINE:READLINE_POINT}
  local key rest row head len sel=0 first=1 dirty=1 i top lines
  local -a out items
  while true; do
    if (( dirty )); then
      mapfile -t out < <(python3 "$NUDGE_DIR/nudge.py" "$left" 2>/dev/null)
      len=${out[0]:-0} items=("${out[@]:1}") sel=0 dirty=0
      if (( first && ${#items[@]} <= 1 )); then
        (( ${#items[@]} )) && _nudge_take
        break
      fi
      first=0
    fi
    top=$(( sel > 7 ? sel - 7 : 0 )) lines=0
    head="> $left"
    (( ${#head} >= COLUMNS )) && head=${head: -COLUMNS+1}
    printf '\r\e[J%s' "$head" >/dev/tty
    for (( i = top; i < top + 8 && i < ${#items[@]}; i++ )); do
      printf -v row '  %-28s %s' "${items[i]%%$'\t'*}" "${items[i]#*$'\t'}"
      row=${row:0:COLUMNS-1}
      (( i == sel )) && row=$'\e[7m'$row$'\e[0m'
      printf '\n%s' "$row" >/dev/tty
      (( lines++ ))
    done
    (( lines )) && printf '\e[%dA' "$lines" >/dev/tty
    IFS= read -rsn1 -d '' key </dev/tty || break
    case $key in
      $'\e')
        rest=; IFS= read -rsn2 -t 0.05 rest </dev/tty
        case $rest in
          '[A'|OA) (( ${#items[@]} )) && sel=$(( (sel - 1 + ${#items[@]}) % ${#items[@]} )) ;;
          '[B'|OB) (( ${#items[@]} )) && sel=$(( (sel + 1) % ${#items[@]} )) ;;
          *) break ;;
        esac ;;
      $'\t'|$'\n'|$'\r') (( ${#items[@]} )) && _nudge_take; break ;;
      $'\x7f'|$'\b') left=${left%?} dirty=1 ;;
      [[:print:]]) left+=$key dirty=1 ;;
      *) break ;;
    esac
  done
  printf '\r\e[J' >/dev/tty
  READLINE_LINE=$left$right
  READLINE_POINT=${#left}
}

# uses the caller's locals
_nudge_take() {
  local value=${items[sel]%%$'\t'*}
  left=${left:0:${#left}-len}$value
  [[ $value == */ || $value == *= ]] || left+=' '
}

bind -x '"\t": _nudge_menu'
bind -m vi-insert -x '"\t": _nudge_menu'
