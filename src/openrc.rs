use crate::backend::{is_in_path, Backend, ExecPlan};
use rust_i18n::t;
use std::collections::HashSet;
use std::env;
use std::io::{self, IsTerminal, Write};
use std::path::Path;
use std::process::Command;

/// Checks if the current system is running OpenRC.
/// `POGO_FORCE_OPENRC=1` can be used in isolated tests.
pub fn is_openrc_system() -> bool {
    if env::var("POGO_FORCE_OPENRC").ok().as_deref() == Some("1") {
        return true;
    }
    if env::var("POGO_FORCE_OPENRC").ok().as_deref() == Some("0") {
        return false;
    }
    Path::new("/run/openrc").exists() && is_in_path("rc-update")
}

fn is_interactive() -> bool {
    if env::var("POGO_FORCE_INTERACTIVE").ok().as_deref() == Some("1") {
        return true;
    }
    io::stdin().is_terminal()
}

/// Strips repo prefix (e.g. `extra/docker`) and version constraints (e.g. `docker>=20`).
pub fn normalize_pkg_name(raw: &str) -> String {
    let without_repo = raw.rsplit('/').next().unwrap_or(raw);
    let end = without_repo
        .find(['>', '<', '='])
        .unwrap_or(without_repo.len());
    without_repo[..end].trim().to_string()
}

/// Parses a yes/no response using the current locale's `yes_answers` list
/// (always accepting `y` and `yes` as universal fallbacks).
pub fn is_yes_response(input: &str) -> bool {
    let ans = input.trim().to_lowercase();
    if ans.is_empty() {
        return false;
    }
    if ans == "y" || ans == "yes" {
        return true;
    }
    let localized = t!("yes_answers");
    localized
        .split(',')
        .map(|s| s.trim().to_lowercase())
        .any(|valid| !valid.is_empty() && valid == ans)
}

fn prompt_yes_no(message: &str) -> bool {
    let yn = t!("prompt_yn");
    eprint!("[pogo] {} {} ", message, yn);
    let _ = io::stderr().flush();

    let mut line = String::new();
    if io::stdin().read_line(&mut line).is_err() {
        return false;
    }
    is_yes_response(&line)
}

fn pacman_pkg_installed(pkg: &str) -> bool {
    Command::new("pacman")
        .args(["-Q", pkg])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn pacman_pkg_in_repos(pkg: &str) -> bool {
    Command::new("pacman")
        .args(["-Si", pkg])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Lists OpenRC service names provided by an installed package (files directly inside `/etc/init.d/`).
fn initd_services_for_pkg(pkg: &str) -> Vec<String> {
    let output = match Command::new("pacman").args(["-Qlq", pkg]).output() {
        Ok(o) if o.status.success() => o,
        _ => return Vec::new(),
    };

    let mut services = Vec::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("/etc/init.d/") {
            if !rest.is_empty() && !rest.contains('/') {
                services.push(rest.to_string());
            }
        }
    }
    services.sort();
    services.dedup();
    services
}

fn is_service_enabled_default(service: &str) -> bool {
    Path::new("/etc/runlevels/default").join(service).exists()
}

fn enable_and_maybe_start_services(services: &[String], explain: bool, dry_run: bool) {
    for svc in services {
        let add_plan = ExecPlan::new(
            "rc-update",
            vec!["add".into(), svc.clone(), "default".into()],
            true,
        );
        if add_plan.run(explain, dry_run) == std::process::ExitCode::SUCCESS {
            eprintln!("[pogo] {}", t!("openrc_enabled", service = svc));

            let start_msg = t!("openrc_start_now", service = svc);
            if prompt_yes_no(&start_msg) {
                let start_plan =
                    ExecPlan::new("rc-service", vec![svc.clone(), "start".into()], true);
                let _ = start_plan.run(explain, dry_run);
            }
        }
    }
}

/// Extracts target package names from raw pacman passthrough arguments
/// if and only if the invocation is a package-installing `-S` operation without `--noconfirm`.
pub fn extract_pacman_install_targets(args: &[String]) -> Option<Vec<String>> {
    let mut op_sync = false;
    let mut non_install_flag = false;
    let mut no_confirm = false;
    let mut skip_next = false;
    let mut targets = Vec::new();

    for arg in args {
        if skip_next {
            skip_next = false;
            continue;
        }
        if arg == "--" {
            continue;
        }
        if arg.starts_with("--") {
            let flag = arg.split('=').next().unwrap_or(arg);
            match flag {
                "--sync" => op_sync = true,
                "--noconfirm" => no_confirm = true,
                "--search" | "--info" | "--list" | "--groups" | "--print" | "--clean"
                | "--downloadonly" | "--help" | "--version" => non_install_flag = true,
                "--config" | "--root" | "--dbpath" | "--cachedir" | "--arch" | "--ignore"
                | "--ignoregroup" | "--overwrite" | "--assume-installed" | "--print-format"
                    if !arg.contains('=') =>
                {
                    skip_next = true;
                }
                _ => {}
            }
        } else if arg.starts_with('-') && arg.len() > 1 {
            for ch in arg[1..].chars() {
                match ch {
                    'S' => op_sync = true,
                    's' | 'i' | 'l' | 'g' | 'p' | 'c' | 'w' | 'h' | 'V' => {
                        non_install_flag = true;
                    }
                    'r' | 'b' => skip_next = true,
                    _ => {}
                }
            }
        } else {
            targets.push(arg.clone());
        }
    }

    if op_sync && !non_install_flag && !no_confirm && !targets.is_empty() {
        Some(targets)
    } else {
        None
    }
}

/// Offers to install and/or enable OpenRC services for freshly installed packages.
pub fn offer_openrc_services(
    raw_packages: &[String],
    backend: Backend,
    explain: bool,
    dry_run: bool,
    no_confirm: bool,
) {
    if dry_run || no_confirm || raw_packages.is_empty() || !is_openrc_system() || !is_interactive()
    {
        return;
    }

    let bin = backend.bin();
    let sudo_for_write = !backend.is_aur_helper();
    let mut seen = HashSet::new();

    for raw in raw_packages {
        let pkg = normalize_pkg_name(raw);
        if pkg.is_empty() || !seen.insert(pkg.clone()) {
            continue;
        }

        // Case A: companion `<pkg>-openrc` package exists in repos and isn't installed yet
        if !pkg.ends_with("-openrc") {
            let openrc_pkg = format!("{}-openrc", pkg);
            if !pacman_pkg_installed(&openrc_pkg) && pacman_pkg_in_repos(&openrc_pkg) {
                let msg = t!(
                    "openrc_pkg_available",
                    pkg = &pkg,
                    openrc_pkg = &openrc_pkg
                );
                if prompt_yes_no(&msg) {
                    let install_plan = ExecPlan::new(
                        bin,
                        vec!["-S".into(), "--needed".into(), openrc_pkg.clone()],
                        sudo_for_write,
                    );
                    if install_plan.run(explain, dry_run) == std::process::ExitCode::SUCCESS {
                        let services = initd_services_for_pkg(&openrc_pkg);
                        let to_enable: Vec<String> = services
                            .into_iter()
                            .filter(|s| !is_service_enabled_default(s))
                            .collect();
                        enable_and_maybe_start_services(&to_enable, explain, dry_run);
                    }
                }
                continue;
            }
        }

        // Case B: the package itself ships `/etc/init.d/<svc>` script(s) not yet enabled
        let services: Vec<String> = initd_services_for_pkg(&pkg)
            .into_iter()
            .filter(|s| !is_service_enabled_default(s))
            .collect();

        if !services.is_empty() {
            let list = services.join(", ");
            let msg = t!("openrc_svc_available", pkg = &pkg, services = &list);
            if prompt_yes_no(&msg) {
                enable_and_maybe_start_services(&services, explain, dry_run);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{extract_pacman_install_targets, is_yes_response, normalize_pkg_name};

    fn args(slice: &[&str]) -> Vec<String> {
        slice.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn test_normalize_pkg_name() {
        assert_eq!(normalize_pkg_name("docker"), "docker");
        assert_eq!(normalize_pkg_name("extra/docker"), "docker");
        assert_eq!(normalize_pkg_name("docker>=24.0"), "docker");
        assert_eq!(normalize_pkg_name("world/openssh=9.8"), "openssh");
    }

    #[test]
    fn test_extract_pacman_install_targets() {
        assert_eq!(
            extract_pacman_install_targets(&args(&["-S", "docker", "nginx"])),
            Some(args(&["docker", "nginx"]))
        );
        assert_eq!(
            extract_pacman_install_targets(&args(&["-Syu", "docker"])),
            Some(args(&["docker"]))
        );
        assert_eq!(
            extract_pacman_install_targets(&args(&["-S", "--needed", "docker"])),
            Some(args(&["docker"]))
        );
        assert_eq!(extract_pacman_install_targets(&args(&["-Syu"])), None);
        assert_eq!(
            extract_pacman_install_targets(&args(&["-Ss", "docker"])),
            None
        );
        assert_eq!(
            extract_pacman_install_targets(&args(&["-S", "--noconfirm", "docker"])),
            None
        );
        assert_eq!(
            extract_pacman_install_targets(&args(&["-Rns", "docker"])),
            None
        );
    }

    #[test]
    fn test_localized_yes_response() {
        rust_i18n::set_locale("pt_BR");
        assert!(is_yes_response("s"));
        assert!(is_yes_response("S"));
        assert!(is_yes_response("sim"));
        assert!(is_yes_response("y"));
        assert!(!is_yes_response("n"));
        assert!(!is_yes_response(""));

        rust_i18n::set_locale("fr");
        assert!(is_yes_response("o"));
        assert!(is_yes_response("oui"));
        assert!(is_yes_response("y"));
        assert!(!is_yes_response("n"));

        rust_i18n::set_locale("de");
        assert!(is_yes_response("j"));
        assert!(is_yes_response("ja"));
        assert!(!is_yes_response("n"));
    }
}
