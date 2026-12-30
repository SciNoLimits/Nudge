# Nudge for zsh: popup as you type
typeset -g _n_last= _n_sel=0 _n_count=0 _n_len=0 _n_val= _n_hide=0 _n_off=0
typeset -ga _n_hl
_n_clear() { POSTDISPLAY=; region_highlight=("${(@)region_highlight:|_n_hl}"); _n_hl=() }
_n_redraw() {
  _n_clear
  [[ $LBUFFER != $_n_last ]] && { _n_last=$LBUFFER _n_sel=0 _n_hide=0 }
  _n_count=0
  (( _n_off || _n_hide || CURSOR != $#BUFFER || ! $#BUFFER )) && return 0
  local zero='%([BSUbfksu]|([FK]|){*})' p i start at indent
  p=${(S%%)PROMPT//$~zero/}; p=${p##*$'\n'}
  local -a out
  out=("${(@f)$(__BIN__ popup $_n_sel $#p $COLUMNS "$LBUFFER" 2>/dev/null)}")
  (( $#out > 6 )) || return 0
  _n_count=$out[1] _n_len=$out[2] _n_val=$out[4]
  at=${out[3]% *} indent=${out[3]#* }
  for (( i = 7; i <= $#out; i++ )); do
    start=$(( $#BUFFER + $#POSTDISPLAY + 1 + indent ))
    POSTDISPLAY+=$'\n'$out[i]
    _n_hl+=("$start $(( $#BUFFER + $#POSTDISPLAY )) ${out[i - 7 == at ? 6 : 5]}")
  done
  region_highlight+=("${_n_hl[@]}")
}
_n_down() { if (( _n_count )); then (( _n_sel = (_n_sel + 1) % _n_count )); else zle down-line-or-history; fi }
_n_up() {
  if (( _n_count && _n_sel > 0 )); then (( _n_sel-- ))
  else zle up-line-or-history; _n_hide=1 _n_last=$LBUFFER; fi
}
_n_accept() {
  (( _n_count )) || { zle expand-or-complete; return }
  LBUFFER=${LBUFFER[1,$#LBUFFER-_n_len]}$_n_val
  [[ $_n_val == */ || $_n_val == *= ]] || LBUFFER+=' '
}
_n_dismiss() { if (( _n_count )); then _n_hide=1; else zle send-break; fi }
_n_finish() { _n_clear; _n_last= _n_count=0 _n_hide=0 }
nudge() {
  case $1 in
    off) _n_off=1 ;;
    on) _n_off=0 ;;
    *) __BIN__ "$@" ;;
  esac
}
zle -N _n_down; zle -N _n_up; zle -N _n_accept; zle -N _n_dismiss
bindkey '^[[B' _n_down '^[OB' _n_down '^[[A' _n_up '^[OA' _n_up '^I' _n_accept '^G' _n_dismiss
autoload -Uz add-zle-hook-widget
add-zle-hook-widget line-pre-redraw _n_redraw
add-zle-hook-widget line-finish _n_finish
