# Nudge for fish 3.4+
# Loaded with `| source`, stdin is a pipe here, so the terminal is taken from stderr.
if status is-interactive; and isatty stdout; and isatty stderr; and test "$TERM" != dumb
    if test "$NUDGE_TTY" != (tty <&2)
        __BIN__ wrap fish <&2
        set -l rc $status
        # 222: could not start, 101: crashed. Stay in a plain shell then.
        contains -- $rc 222 101; or exit $rc
    else
        function _nudge_prompt --on-event fish_prompt
            command sh -c 'umask 077; env -0 >| "$NUDGE_ENV"' 2>/dev/null
            printf '\e]697;D;%s\a' $PWD
            # mark the end of the prompt, again if a theme has replaced it
            if not functions fish_prompt | string match -q '*697;S*'
                functions -q fish_prompt; or function fish_prompt
                    echo -n '> '
                end
                functions -e _nudge_fish_prompt
                functions -c fish_prompt _nudge_fish_prompt
                function fish_prompt
                    _nudge_fish_prompt
                    printf '\e]697;S\a'
                end
            end
        end
        function _nudge_preexec --on-event fish_preexec
            printf '\e]697;E\a'
        end
        function nudge
            switch "$argv[1]"
                case on off
                    printf '\e]697;%s\a' $argv[1]
                case '*'
                    __BIN__ $argv
            end
        end
    end
end
