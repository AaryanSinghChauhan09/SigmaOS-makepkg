//! sigmaos-makepkg — CLI entry point.
//!
//! `--printsrcinfo` is handled natively by the Rust PKGBUILD parser
//! (emits `.SRCINFO` for AUR/devtools). All other invocations dispatch
//! to the `sigmaos-makepkg` shell script in this repository (installed
//! to PATH on SigmaOS systems), found on PATH first, then next to the
//! crate manifest for development checkouts.

use std::env;
use std::path::PathBuf;
use std::process::{exit, Command};

fn find_script() -> Option<PathBuf> {
    // Prefer an installed copy on PATH.
    if let Some(paths) = env::var_os("PATH") {
        for dir in env::split_paths(&paths) {
            let cand = dir.join("sigmaos-makepkg");
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    // Development checkout: script sits at the repository root.
    let local = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("sigmaos-makepkg");
    local.is_file().then_some(local)
}

/// Handle `--printsrcinfo [PKGBUILD]` natively.
/// Returns `Some(exit_code)` when the flag was present.
fn try_printsrcinfo(args: &[String]) -> Option<i32> {
    if args.first().map(String::as_str) != Some("--printsrcinfo") {
        return None;
    }
    let path = args.get(1).map(String::as_str).unwrap_or("PKGBUILD");
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("[makepkg] cannot read {path}: {e}");
            return Some(1);
        }
    };
    match sigmaos_makepkg::parse(&text) {
        Ok(p) => {
            print!("{}", sigmaos_makepkg::srcinfo::render_srcinfo(&p));
            Some(0)
        }
        Err(e) => {
            eprintln!("[makepkg] {e}");
            Some(1)
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if let Some(code) = try_printsrcinfo(&args) {
        exit(code);
    }
    let Some(script) = find_script() else {
        eprintln!("[makepkg] sigmaos-makepkg script not found on PATH or in repo");
        exit(1);
    };
    match Command::new(script).args(&args).status() {
        Ok(s) => exit(s.code().unwrap_or(1)),
        Err(e) => {
            eprintln!("[makepkg] failed to run builder: {e}");
            exit(1);
        }
    }
}
