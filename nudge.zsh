# Nudge: dropdown completions for zsh. Source this from ~/.zshrc
typeset -g NUDGE_DIR=${0:A:h} _nudge_last= _nudge_sel=1 _nudge_len=0 _nudge_off=0
typeset -ga _nudge_items _nudge_descs _nudge_hl

_nudge_query() {
  local ins desc
  _nudge_items=() _nudge_descs=() _nudge_len=0
  { IFS= read -r _nudge_len
    while IFS=$'\t' read -r ins desc; do
      _nudge_items+=("$ins") _nudge_descs+=("$desc")
    done
  } < <(python3 "$NUDGE_DIR/nudge.py" "$LBUFFER" 2>/dev/null)
}

_nudge_clear() {
  POSTDISPLAY=
  region_highlight=("${(@)region_highlight:|_nudge_hl}")
  _nudge_hl=()
}

_nudge_visible() { (( $#_nudge_items && !_nudge_off && CURSOR == $#BUFFER )) }

_nudge_redraw() {
  _nudge_clear
  if [[ $LBUFFER != $_nudge_last ]]; then
    _nudge_last=$LBUFFER _nudge_sel=1 _nudge_off=0
    if [[ -n $LBUFFER ]]; then _nudge_query; else _nudge_items=(); fi
  fi
  _nudge_visible || return 0
  local i row start first=$(( _nudge_sel > 6 ? _nudge_sel - 5 : 1 ))
  for (( i = first; i < first + 6 && i <= $#_nudge_items; i++ )); do
    row="  ${(r:28:)_nudge_items[i]} ${_nudge_descs[i]}"
    row=${row[1,COLUMNS-1]}
    start=$(( $#BUFFER + $#POSTDISPLAY + 1 ))
    POSTDISPLAY+=$'\n'$row
    if (( i == _nudge_sel )); then
      _nudge_hl+=("$start $(( start + $#row )) standout")
    else
      _nudge_hl+=("$start $(( start + $#row )) fg=8")
    fi
  done
  region_highlight+=("${_nudge_hl[@]}")
}

_nudge_down() {
  if _nudge_visible; then (( _nudge_sel = _nudge_sel % $#_nudge_items + 1 ))
  else zle down-line-or-history; fi
}
_nudge_up() {
  if _nudge_visible && (( _nudge_sel > 1 )); then (( _nudge_sel-- ))
  else _nudge_off=1; zle up-line-or-history; _nudge_last=$LBUFFER; fi
}
_nudge_accept() {
  _nudge_visible || { zle expand-or-complete; return }
  local ins=$_nudge_items[_nudge_sel]
  LBUFFER=${LBUFFER[1,$#LBUFFER-_nudge_len]}$ins
  [[ $ins == */ || $ins == *= ]] || LBUFFER+=' '
}
_nudge_dismiss() {
  if _nudge_visible; then _nudge_off=1; else zle send-break; fi
}
_nudge_finish() { _nudge_clear; _nudge_last= _nudge_items=() _nudge_off=0 }

zle -N _nudge_down; zle -N _nudge_up; zle -N _nudge_accept; zle -N _nudge_dismiss
bindkey '^[[B' _nudge_down '^[OB' _nudge_down '^[[A' _nudge_up '^[OA' _nudge_up
bindkey '^I' _nudge_accept '^G' _nudge_dismiss
autoload -Uz add-zle-hook-widget
add-zle-hook-widget line-pre-redraw _nudge_redraw
add-zle-hook-widget line-finish _nudge_finish
