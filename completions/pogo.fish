# Fish completion for pogo (LSD_OS)
# Install to: /usr/share/fish/vendor_completions.d/pogo.fish

function __pogo_needs_command
    set -l cmd (commandline -opc)
    for c in $cmd[2..-1]
        switch $c
            case --explain --dry-run
                continue
            case '*'
                return 1
        end
    end
    return 0
end

function __pogo_using_command
    set -l cmd (commandline -opc)
    for c in $cmd[2..-1]
        switch $c
            case --explain --dry-run
                continue
            case $argv
                return 0
            case '*'
                return 1
        end
    end
    return 1
end

function __pogo_repo_pkgs
    pacman -Sl 2>/dev/null | awk '!seen[$2]++ {print $2 "\t" $1}'
    if test -f "$HOME/.cache/yay/completion.cache"
        awk -F'\t' '{print $1 "\tAUR"}' "$HOME/.cache/yay/completion.cache" 2>/dev/null
    end
end

function __pogo_installed_pkgs
    pacman -Qnq 2>/dev/null | awk '{print $1 "\trepo"}'
    pacman -Qmq 2>/dev/null | awk '{print $1 "\tAUR"}'
end

# Disable default file completion unless explicitly needed
complete -c pogo -f

# Global flags
complete -c pogo -l explain -d 'Show translated pacman/AUR command before executing'
complete -c pogo -l dry-run -d 'Print translated command without executing'
complete -c pogo -n __pogo_needs_command -s h -l help -d 'Show help message'
complete -c pogo -n __pogo_needs_command -s V -l version -d 'Show version'

# APT-style subcommands
complete -c pogo -n __pogo_needs_command -a update -d 'Refresh package databases (with LSD_OS warning)'
complete -c pogo -n __pogo_needs_command -a upgrade -d 'Upgrade all installed packages (-Syu)'
complete -c pogo -n __pogo_needs_command -a full-upgrade -d 'Full system upgrade (-Syu)'
complete -c pogo -n __pogo_needs_command -a dist-upgrade -d 'Alias for full-upgrade (-Syu)'
complete -c pogo -n __pogo_needs_command -a install -d 'Install one or more packages'
complete -c pogo -n __pogo_needs_command -a reinstall -d 'Reinstall one or more packages'
complete -c pogo -n __pogo_needs_command -a remove -d 'Remove packages and unused dependencies (-Rs)'
complete -c pogo -n __pogo_needs_command -a purge -d 'Remove packages, dependencies and configs (-Rns)'
complete -c pogo -n __pogo_needs_command -a autoremove -d 'Remove orphaned dependencies'
complete -c pogo -n __pogo_needs_command -a autopurge -d 'Alias for autoremove'
complete -c pogo -n __pogo_needs_command -a search -d 'Search for packages in repositories'
complete -c pogo -n __pogo_needs_command -a show -d 'Show detailed package information'
complete -c pogo -n __pogo_needs_command -a list -d 'List packages (--installed or --upgradable)'
complete -c pogo -n __pogo_needs_command -a clean -d 'Clean old package cache (-Sc)'
complete -c pogo -n __pogo_needs_command -a autoclean -d 'Alias for clean'
complete -c pogo -n __pogo_needs_command -a changelog -d 'Show package changelog'
complete -c pogo -n __pogo_needs_command -a download -d 'Download package without installing'
complete -c pogo -n __pogo_needs_command -a edit-sources -d 'Edit /etc/pacman.conf'
complete -c pogo -n __pogo_needs_command -a policy -d 'Not applicable on LSD_OS'
complete -c pogo -n __pogo_needs_command -a source -d 'Not applicable directly on LSD_OS'
complete -c pogo -n __pogo_needs_command -a build-dep -d 'Not applicable directly on LSD_OS'
complete -c pogo -n __pogo_needs_command -a satisfy -d 'Not applicable directly on LSD_OS'
complete -c pogo -n __pogo_needs_command -a hold -d 'Blocked on LSD_OS (rolling release)'
complete -c pogo -n __pogo_needs_command -a unhold -d 'Blocked on LSD_OS (rolling release)'
complete -c pogo -n __pogo_needs_command -a help -d 'Show help message'

# Subcommand options
complete -c pogo -n '__pogo_using_command upgrade full-upgrade dist-upgrade install reinstall remove purge autoremove autopurge clean autoclean' -s y -l yes -d 'Assume yes (--noconfirm)'
complete -c pogo -n '__pogo_using_command install' -s f -l fix-broken -d 'Show LSD_OS notice'
complete -c pogo -n '__pogo_using_command install' -l reinstall -d 'Force reinstall'
complete -c pogo -n '__pogo_using_command list' -l installed -d 'List installed packages'
complete -c pogo -n '__pogo_using_command list' -l upgradable -d 'List upgradable packages'

# Dynamic package completions
complete -c pogo -n '__pogo_using_command install show download -S -Si -Sw' -a '(__pogo_repo_pkgs)'
complete -c pogo -n '__pogo_using_command install -U -Qo' -F
complete -c pogo -n '__pogo_using_command reinstall remove purge changelog -R -Rs -Rns -Qi -Ql -Qc' -a '(__pogo_installed_pkgs)'
