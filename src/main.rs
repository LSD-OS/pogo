mod backend;
mod cli;
mod i18n;
mod openrc;
mod translator;

rust_i18n::i18n!("locales", fallback = "en");

use backend::{pacman_args_need_sudo, Backend, ExecPlan};
use clap::Parser;
use cli::Cli;
use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    i18n::init_locale();

    let raw_args: Vec<String> = env::args().skip(1).collect();

    // Extract pogo's own global flags (--explain / --dry-run) before any `--` separator
    let mut explain = false;
    let mut dry_run = false;
    let mut after_double_dash = false;
    let mut filtered_args: Vec<String> = Vec::with_capacity(raw_args.len());

    for arg in &raw_args {
        if !after_double_dash {
            if arg == "--" {
                after_double_dash = true;
                filtered_args.push(arg.clone());
                continue;
            }
            match arg.as_str() {
                "--explain" => {
                    explain = true;
                    continue;
                }
                "--dry-run" => {
                    dry_run = true;
                    continue;
                }
                _ => {}
            }
        }
        filtered_args.push(arg.clone());
    }

    let backend = Backend::detect();

    // Direct passthrough for native pacman flags (starts with '-' and isn't pogo --help/-h/--version/-V)
    if let Some(first) = filtered_args.first() {
        if first.starts_with('-')
            && first != "--help"
            && first != "-h"
            && first != "--version"
            && first != "-V"
            && first != "--"
        {
            let needs_sudo = !backend.is_aur_helper() && pacman_args_need_sudo(&filtered_args);
            let plan = ExecPlan::new(backend.bin(), filtered_args.clone(), needs_sudo);
            let code = plan.run(explain, dry_run);
            if code == ExitCode::SUCCESS {
                if let Some(targets) = openrc::extract_pacman_install_targets(&filtered_args) {
                    openrc::offer_openrc_services(&targets, backend, explain, dry_run, false);
                }
            }
            return code;
        }
    }

    // Parse as APT-style subcommand
    let cli = Cli::parse();
    translator::execute_apt_command(cli.command, backend, cli.explain, cli.dry_run)
}
