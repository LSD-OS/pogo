use crate::backend::{Backend, ExecPlan};
use crate::cli::AptCommand;
use crate::openrc;
use rust_i18n::t;
use std::env;
use std::process::{Command, ExitCode};

fn is_local_or_url_pkg(p: &str) -> bool {
    p.ends_with(".pkg.tar.zst")
        || p.ends_with(".pkg.tar.xz")
        || p.ends_with(".pkg.tar.gz")
        || p.ends_with(".pkg.tar")
        || p.starts_with("./")
        || p.starts_with("../")
        || p.starts_with('/')
        || p.starts_with("http://")
        || p.starts_with("https://")
}

pub fn execute_apt_command(cmd: AptCommand, backend: Backend, explain: bool, dry_run: bool) -> ExitCode {
    let bin = backend.bin();
    let sudo_for_write = !backend.is_aur_helper();

    match cmd {
        AptCommand::Update => {
            eprintln!("[pogo] {}", t!("update_warning"));
            let plan = ExecPlan::new(bin, vec!["-Sy".into()], sudo_for_write);
            plan.run(explain, dry_run)
        }

        AptCommand::Upgrade { yes } | AptCommand::FullUpgrade { yes } => {
            let mut args = vec!["-Syu".into()];
            if yes {
                args.push("--noconfirm".into());
            }
            ExecPlan::new(bin, args, sudo_for_write).run(explain, dry_run)
        }

        AptCommand::Install {
            yes,
            fix_broken,
            reinstall,
            packages,
        } => {
            if fix_broken {
                eprintln!("[pogo] {}", t!("no_equiv_fix_broken"));
                if packages.is_empty() {
                    return ExitCode::SUCCESS;
                }
            }
            if packages.is_empty() {
                eprintln!("[pogo] {}", t!("no_packages_specified"));
                return ExitCode::FAILURE;
            }

            let is_local = packages.iter().all(|p| is_local_or_url_pkg(p));

            let mut args = vec![if is_local { "-U".into() } else { "-S".into() }];
            if !reinstall {
                args.push("--needed".into());
            }
            if yes {
                args.push("--noconfirm".into());
            }
            args.extend(packages.iter().cloned());
            let code = ExecPlan::new(bin, args, sudo_for_write).run(explain, dry_run);
            if code == ExitCode::SUCCESS && !is_local {
                openrc::offer_openrc_services(&packages, backend, explain, dry_run, yes);
            }
            code
        }

        AptCommand::Reinstall { yes, packages } => {
            if packages.is_empty() {
                eprintln!("[pogo] {}", t!("no_packages_specified"));
                return ExitCode::FAILURE;
            }
            let mut args = vec!["-S".into()];
            if yes {
                args.push("--noconfirm".into());
            }
            args.extend(packages);
            ExecPlan::new(bin, args, sudo_for_write).run(explain, dry_run)
        }

        AptCommand::Remove { yes, packages } => {
            if packages.is_empty() {
                eprintln!("[pogo] {}", t!("no_packages_specified"));
                return ExitCode::FAILURE;
            }
            let mut args = vec!["-Rs".into()];
            if yes {
                args.push("--noconfirm".into());
            }
            args.extend(packages);
            ExecPlan::new(bin, args, sudo_for_write).run(explain, dry_run)
        }

        AptCommand::Purge { yes, packages } => {
            if packages.is_empty() {
                eprintln!("[pogo] {}", t!("no_packages_specified"));
                return ExitCode::FAILURE;
            }
            let mut args = vec!["-Rns".into()];
            if yes {
                args.push("--noconfirm".into());
            }
            args.extend(packages);
            ExecPlan::new(bin, args, sudo_for_write).run(explain, dry_run)
        }

        AptCommand::Autoremove { yes } => {
            let output = Command::new("pacman").args(["-Qdtq"]).output();
            let orphans: Vec<String> = match output {
                Ok(out) => String::from_utf8_lossy(&out.stdout)
                    .lines()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect(),
                Err(err) => {
                    eprintln!("[pogo] {}: {}", t!("exec_error", bin = "pacman"), err);
                    return ExitCode::FAILURE;
                }
            };

            if orphans.is_empty() {
                println!("[pogo] {}", t!("no_orphans"));
                return ExitCode::SUCCESS;
            }

            let mut args = vec!["-Rns".into()];
            if yes {
                args.push("--noconfirm".into());
            }
            args.extend(orphans);
            ExecPlan::new(bin, args, sudo_for_write).run(explain, dry_run)
        }

        AptCommand::Search { terms } => {
            if terms.is_empty() {
                eprintln!("[pogo] {}", t!("no_packages_specified"));
                return ExitCode::FAILURE;
            }
            let mut args = vec!["-Ss".into()];
            args.extend(terms);
            ExecPlan::new(bin, args, false).run(explain, dry_run)
        }

        AptCommand::Show { packages } => {
            if packages.is_empty() {
                eprintln!("[pogo] {}", t!("no_packages_specified"));
                return ExitCode::FAILURE;
            }
            let mut args = vec!["-Si".into()];
            args.extend(packages);
            ExecPlan::new(bin, args, false).run(explain, dry_run)
        }

        AptCommand::List {
            installed,
            upgradable,
            pattern,
        } => {
            if upgradable {
                ExecPlan::new(bin, vec!["-Qu".into()], false).run(explain, dry_run)
            } else if installed {
                let args = match pattern {
                    Some(pat) => vec!["-Qs".into(), pat],
                    None => vec!["-Q".into()],
                };
                ExecPlan::new("pacman", args, false).run(explain, dry_run)
            } else {
                let args = match pattern {
                    Some(pat) => vec!["-Ss".into(), pat],
                    None => vec!["-Sl".into()],
                };
                ExecPlan::new(bin, args, false).run(explain, dry_run)
            }
        }

        AptCommand::Clean { yes } => {
            let mut args = vec!["-Sc".into()];
            if yes {
                args.push("--noconfirm".into());
            }
            ExecPlan::new(bin, args, sudo_for_write).run(explain, dry_run)
        }

        AptCommand::Changelog { package } => {
            ExecPlan::new("pacman", vec!["-Qc".into(), package], false).run(explain, dry_run)
        }

        AptCommand::Download { packages } => {
            if packages.is_empty() {
                eprintln!("[pogo] {}", t!("no_packages_specified"));
                return ExitCode::FAILURE;
            }
            let mut args = vec!["-Sw".into()];
            args.extend(packages);
            ExecPlan::new(bin, args, sudo_for_write).run(explain, dry_run)
        }

        AptCommand::EditSources => {
            let editor_raw = env::var("EDITOR")
                .ok()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "nano".to_string());
            let mut parts = editor_raw.split_whitespace();
            let program = parts.next().unwrap_or("nano").to_string();
            let mut args: Vec<String> = parts.map(|s| s.to_string()).collect();
            args.push("/etc/pacman.conf".into());
            ExecPlan::new(program, args, true).run(explain, dry_run)
        }

        AptCommand::Policy { .. } => {
            eprintln!("[pogo] {}", t!("no_equiv_policy"));
            ExitCode::SUCCESS
        }

        AptCommand::Source { .. } => {
            eprintln!("[pogo] {}", t!("no_equiv_source"));
            ExitCode::SUCCESS
        }

        AptCommand::BuildDep { .. } => {
            eprintln!("[pogo] {}", t!("no_equiv_build_dep"));
            ExitCode::SUCCESS
        }

        AptCommand::Satisfy { .. } => {
            eprintln!("[pogo] {}", t!("no_equiv_satisfy"));
            ExitCode::SUCCESS
        }

        AptCommand::Hold { .. } => {
            eprintln!("[pogo] {}", t!("no_equiv_hold"));
            ExitCode::FAILURE
        }
    }
}
