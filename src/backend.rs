use rust_i18n::t;
use std::env;
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, ExitCode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    Paru,
    Yay,
    Pacman,
}

impl Backend {
    pub fn detect() -> Self {
        // AUR helpers (paru/yay) refuse to run as root; when invoked via `sudo pogo ...`,
        // fall back cleanly to `pacman`.
        if is_root() {
            return Backend::Pacman;
        }

        if is_in_path("paru") {
            Backend::Paru
        } else if is_in_path("yay") {
            Backend::Yay
        } else {
            Backend::Pacman
        }
    }

    pub fn bin(&self) -> &'static str {
        match self {
            Backend::Paru => "paru",
            Backend::Yay => "yay",
            Backend::Pacman => "pacman",
        }
    }

    pub fn is_aur_helper(&self) -> bool {
        matches!(self, Backend::Paru | Backend::Yay)
    }
}

pub fn is_in_path(bin: &str) -> bool {
    if let Ok(paths) = env::var("PATH") {
        for dir in env::split_paths(&paths) {
            let full = dir.join(bin);
            if let Ok(meta) = full.metadata() {
                if meta.is_file() && (meta.permissions().mode() & 0o111 != 0) {
                    return true;
                }
            }
        }
    }
    false
}

pub fn is_root() -> bool {
    Command::new("id")
        .arg("-u")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim() == "0")
        .unwrap_or(false)
}

#[derive(Debug, Clone)]
pub struct ExecPlan {
    pub program: String,
    pub args: Vec<String>,
    pub needs_sudo: bool,
}

impl ExecPlan {
    pub fn new(program: impl Into<String>, args: Vec<String>, needs_sudo: bool) -> Self {
        Self {
            program: program.into(),
            args,
            needs_sudo,
        }
    }

    pub fn format_command(&self) -> String {
        let mut parts = Vec::new();
        if self.needs_sudo && !is_root() {
            parts.push("sudo".to_string());
        }
        parts.push(self.program.clone());
        parts.extend(self.args.iter().cloned());
        parts.join(" ")
    }

    pub fn run(&self, explain: bool, dry_run: bool) -> ExitCode {
        if explain || dry_run {
            eprintln!("[pogo] {}", t!("executing", cmd = self.format_command()));
        }
        if dry_run {
            return ExitCode::SUCCESS;
        }

        let mut cmd = if self.needs_sudo && !is_root() {
            let mut c = Command::new("sudo");
            c.arg(&self.program);
            c
        } else {
            Command::new(&self.program)
        };

        cmd.args(&self.args);

        match cmd.status() {
            Ok(status) => match status.code() {
                Some(0) => ExitCode::SUCCESS,
                Some(code) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
                None => ExitCode::FAILURE,
            },
            Err(err) => {
                eprintln!("[pogo] {}: {}", t!("exec_error", bin = &self.program), err);
                ExitCode::FAILURE
            }
        }
    }
}

/// Determines whether a raw pacman flag invocation requires root privileges
/// when executed directly via `pacman` (AUR helpers handle sudo themselves).
pub fn pacman_args_need_sudo(args: &[String]) -> bool {
    let mut op_sync = false;
    let mut op_remove = false;
    let mut op_upgrade = false;
    let mut op_database = false;
    let mut op_files = false;
    let mut op_query = false;
    let mut op_deptest = false;

    let mut flag_help_or_version = false;
    let mut flag_refresh = false;     // -y / --refresh
    let mut flag_sysupgrade = false;  // -u / --sysupgrade
    let mut flag_clean = false;       // -c / --clean
    let mut flag_check = false;       // -k / --check
    let mut flag_readonly_sync = false; // -s/-i/-l/-g/-p

    for arg in args {
        if arg == "--" {
            break;
        }
        if !arg.starts_with('-') || arg == "-" {
            continue;
        }
        if arg.starts_with("--") {
            let flag = arg.split('=').next().unwrap_or(arg);
            match flag {
                "--sync" => op_sync = true,
                "--remove" => op_remove = true,
                "--upgrade" => op_upgrade = true,
                "--database" => op_database = true,
                "--files" => op_files = true,
                "--query" => op_query = true,
                "--deptest" => op_deptest = true,
                "--help" | "--version" => flag_help_or_version = true,
                "--refresh" => flag_refresh = true,
                "--sysupgrade" => flag_sysupgrade = true,
                "--clean" => flag_clean = true,
                "--check" => flag_check = true,
                "--search" | "--info" | "--list" | "--groups" | "--print" | "--print-format" => {
                    flag_readonly_sync = true
                }
                _ => {}
            }
        } else {
            for ch in arg[1..].chars() {
                match ch {
                    'S' => op_sync = true,
                    'R' => op_remove = true,
                    'U' => op_upgrade = true,
                    'D' => op_database = true,
                    'F' => op_files = true,
                    'Q' => op_query = true,
                    'T' => op_deptest = true,
                    'h' | 'V' => flag_help_or_version = true,
                    'y' => flag_refresh = true,
                    'u' => flag_sysupgrade = true,
                    'c' => flag_clean = true,
                    'k' => flag_check = true,
                    's' | 'i' | 'l' | 'g' | 'p' => flag_readonly_sync = true,
                    _ => {}
                }
            }
        }
    }

    if flag_help_or_version || op_query || op_deptest {
        return false;
    }
    if op_remove || op_upgrade {
        return true;
    }
    if op_database {
        return !flag_check;
    }
    if op_files {
        return flag_refresh;
    }
    if op_sync {
        if flag_readonly_sync && !flag_refresh && !flag_sysupgrade && !flag_clean {
            return false;
        }
        return true;
    }

    false
}

#[cfg(test)]
mod tests {
    use super::pacman_args_need_sudo;

    fn args(slice: &[&str]) -> Vec<String> {
        slice.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn test_sudo_detection() {
        assert!(pacman_args_need_sudo(&args(&["-Syu"])));
        assert!(pacman_args_need_sudo(&args(&["-S", "vim"])));
        assert!(pacman_args_need_sudo(&args(&["-Rns", "vim"])));
        assert!(pacman_args_need_sudo(&args(&["-U", "foo.pkg.tar.zst"])));
        assert!(pacman_args_need_sudo(&args(&["-Fy"])));
        assert!(pacman_args_need_sudo(&args(&["-F", "-y"])));
        assert!(pacman_args_need_sudo(&args(&["-D", "--asdeps", "vim"])));
        assert!(pacman_args_need_sudo(&args(&["-Sy", "-s", "vim"])));

        // Read-only commands must NOT need sudo
        assert!(!pacman_args_need_sudo(&args(&["-Ss", "vim"])));
        assert!(!pacman_args_need_sudo(&args(&["-S", "-s", "vim"])));
        assert!(!pacman_args_need_sudo(&args(&["--sync", "--search", "vim"])));
        assert!(!pacman_args_need_sudo(&args(&["-Si", "vim"])));
        assert!(!pacman_args_need_sudo(&args(&["-Sh"])));
        assert!(!pacman_args_need_sudo(&args(&["-S", "--help"])));
        assert!(!pacman_args_need_sudo(&args(&["-Dk"])));
        assert!(!pacman_args_need_sudo(&args(&["-D", "--check"])));
        assert!(!pacman_args_need_sudo(&args(&["-F", "ls"])));
        assert!(!pacman_args_need_sudo(&args(&["-Qi", "bash"])));
        assert!(!pacman_args_need_sudo(&args(&["-T", "bash"])));
    }
}
