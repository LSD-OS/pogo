# Bash completion for pogo (LSD_OS)
# Install to: /usr/share/bash-completion/completions/pogo

_pogo() {
    local cur prev words cword
    if declare -F _init_completion >/dev/null 2>&1; then
        _init_completion || return
    else
        cur="${COMP_WORDS[COMP_CWORD]}"
        prev="${COMP_WORDS[COMP_CWORD-1]}"
        words=("${COMP_WORDS[@]}")
        cword=$COMP_CWORD
    fi

    local subcommands="update upgrade full-upgrade dist-upgrade install reinstall remove purge autoremove autopurge search show list clean autoclean changelog download edit-sources policy source build-dep satisfy hold unhold help"
    local global_opts="--explain --dry-run --help --version -h -V"
    local pacman_ops="-S -Sy -Syu -Ss -Si -Sw -Sc -Scc -R -Rs -Rns -Q -Qe -Qm -Qdt -Qs -Qi -Ql -Qo -Qu -U -F -Fy -Fs -Fl -D -Dk -T"

    # Find active subcommand (skipping global flags)
    local cmd=""
    local i
    for ((i = 1; i < cword; i++)); do
        case "${words[i]}" in
            --explain|--dry-run) continue ;;
            -*) cmd="${words[i]}"; break ;;
            *) cmd="${words[i]}"; break ;;
        esac
    done

    if [[ -z "$cmd" ]]; then
        if [[ "$cur" == -* ]]; then
            COMPREPLY=( $(compgen -W "$global_opts $pacman_ops" -- "$cur") )
        else
            COMPREPLY=( $(compgen -W "$subcommands" -- "$cur") )
        fi
        return
    fi

    case "$cmd" in
        install)
            if [[ "$cur" == -* ]]; then
                COMPREPLY=( $(compgen -W "-y --yes -f --fix-broken --reinstall --explain --dry-run" -- "$cur") )
            elif [[ "$cur" == ./* || "$cur" == /* || "$cur" == ../* ]]; then
                COMPREPLY=( $(compgen -f -- "$cur") )
            else
                COMPREPLY=( $(compgen -W "$(pacman -Ssq 2>/dev/null | sort -u)" -- "$cur") )
            fi
            ;;
        reinstall|remove|purge|changelog)
            if [[ "$cur" == -* ]]; then
                COMPREPLY=( $(compgen -W "-y --yes --explain --dry-run" -- "$cur") )
            else
                COMPREPLY=( $(compgen -W "$(pacman -Qq 2>/dev/null)" -- "$cur") )
            fi
            ;;
        show|download)
            if [[ "$cur" == -* ]]; then
                COMPREPLY=( $(compgen -W "--explain --dry-run" -- "$cur") )
            else
                COMPREPLY=( $(compgen -W "$(pacman -Ssq 2>/dev/null | sort -u)" -- "$cur") )
            fi
            ;;
        upgrade|full-upgrade|dist-upgrade|autoremove|autopurge|clean|autoclean)
            COMPREPLY=( $(compgen -W "-y --yes --explain --dry-run" -- "$cur") )
            ;;
        list)
            COMPREPLY=( $(compgen -W "--installed --upgradable --explain --dry-run" -- "$cur") )
            ;;
        -S|-Si|-Sw)
            COMPREPLY=( $(compgen -W "$(pacman -Ssq 2>/dev/null | sort -u)" -- "$cur") )
            ;;
        -R|-Rs|-Rns|-Qi|-Ql|-Qc)
            COMPREPLY=( $(compgen -W "$(pacman -Qq 2>/dev/null)" -- "$cur") )
            ;;
        -U|-Qo)
            COMPREPLY=( $(compgen -f -- "$cur") )
            ;;
        *)
            if [[ "$cur" == -* ]]; then
                COMPREPLY=( $(compgen -W "--explain --dry-run" -- "$cur") )
            fi
            ;;
    esac
}

complete -F _pogo pogo
