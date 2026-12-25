use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "pogo",
    version,
    about = "APT-friendly wrapper for pacman/AUR helpers on LSD_OS",
    disable_help_subcommand = false
)]
pub struct Cli {
    /// Show the translated pacman/AUR command before executing
    #[arg(long, global = true)]
    pub explain: bool,

    /// Print the translated command without executing it
    #[arg(long, global = true)]
    pub dry_run: bool,

    #[command(subcommand)]
    pub command: AptCommand,
}

#[derive(Subcommand, Debug)]
pub enum AptCommand {
    /// Refresh package databases (with LSD_OS partial-upgrade warning)
    Update,

    /// Upgrade all installed packages (pacman -Syu)
    Upgrade {
        #[arg(short = 'y', long = "yes")]
        yes: bool,
    },

    /// Full system upgrade (pacman -Syu)
    #[command(name = "full-upgrade", alias = "dist-upgrade")]
    FullUpgrade {
        #[arg(short = 'y', long = "yes")]
        yes: bool,
    },

    /// Install one or more packages
    Install {
        #[arg(short = 'y', long = "yes")]
        yes: bool,
        #[arg(short = 'f', long = "fix-broken")]
        fix_broken: bool,
        #[arg(long)]
        reinstall: bool,
        packages: Vec<String>,
    },

    /// Reinstall one or more packages
    Reinstall {
        #[arg(short = 'y', long = "yes")]
        yes: bool,
        packages: Vec<String>,
    },

    /// Remove packages and unused dependencies (pacman -Rs)
    Remove {
        #[arg(short = 'y', long = "yes")]
        yes: bool,
        packages: Vec<String>,
    },

    /// Remove packages, unused dependencies and config files (pacman -Rns)
    Purge {
        #[arg(short = 'y', long = "yes")]
        yes: bool,
        packages: Vec<String>,
    },

    /// Remove orphaned dependencies
    #[command(alias = "autopurge")]
    Autoremove {
        #[arg(short = 'y', long = "yes")]
        yes: bool,
    },

    /// Search for packages in repositories
    Search {
        terms: Vec<String>,
    },

    /// Show detailed package information
    Show {
        packages: Vec<String>,
    },

    /// List packages (--installed or --upgradable)
    List {
        #[arg(long)]
        installed: bool,
        #[arg(long)]
        upgradable: bool,
        pattern: Option<String>,
    },

    /// Clean old package cache
    #[command(alias = "autoclean")]
    Clean {
        #[arg(short = 'y', long = "yes")]
        yes: bool,
    },

    /// Show package changelog
    Changelog {
        package: String,
    },

    /// Download package without installing
    Download {
        packages: Vec<String>,
    },

    /// Edit /etc/pacman.conf
    #[command(name = "edit-sources")]
    EditSources,

    /// Show package versions/priorities (not applicable on LSD_OS)
    Policy {
        packages: Vec<String>,
    },

    /// Download source package (not applicable directly)
    Source {
        packages: Vec<String>,
    },

    /// Install build dependencies (not applicable directly)
    #[command(name = "build-dep")]
    BuildDep {
        packages: Vec<String>,
    },

    /// Satisfy dependency strings (not applicable directly)
    Satisfy {
        deps: Vec<String>,
    },

    /// Hold a package back from upgrades (blocked on LSD_OS)
    #[command(alias = "unhold")]
    Hold {
        packages: Vec<String>,
    },
}
