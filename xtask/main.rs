use std::{env, path::Path, process::Command};

use anyhow::{Context, Result};
use lexopt::prelude::*;

const USAGE: &str = "Usage: cargo xtask <COMMAND>

Commands:
  build [PACKAGE ...]  Build plugins and mu
  run [-- ARGS ...]    Build and run mu
  fmt                 Format Rust and TOML files
";

fn main() {
    if let Err(error) = task() {
        eprintln!("{error:#}");
        std::process::exit(1);
    }
}

fn task() -> Result<()> {
    let mut args = lexopt::Parser::from_env();
    let command = match args.next()? {
        None | Some(Short('h') | Long("help")) => {
            print!("{USAGE}");
            return Ok(());
        }
        Some(Value(command)) => command,
        Some(arg) => return Err(arg.unexpected().into()),
    };
    let package = match command.to_str() {
        Some("build") => "xtask-build",
        Some("run") => "xtask-run",
        Some("fmt") => "xtask-fmt",
        _ => return Err(Value(command).unexpected().into()),
    };
    let mut cargo = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    cargo.current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap());
    cargo.args(["run", "--package", package]);
    if package == "xtask-fmt" && !tombi_available() {
        cargo.args(["--features", "build-tombi"]);
    }
    let status = cargo
        .arg("--")
        .args(args.raw_args()?)
        .status()
        .context("failed to start command")?;
    std::process::exit(status.code().unwrap_or(1));
}

fn tombi_available() -> bool {
    let Some(path) = env::var_os("PATH") else {
        return false;
    };
    env::split_paths(&path).any(|directory| {
        let path = directory.join(format!("tombi{}", env::consts::EXE_SUFFIX));
        let Ok(metadata) = path.metadata() else {
            return false;
        };
        if !metadata.is_file() {
            return false;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            metadata.permissions().mode() & 0o111 != 0
        }
        #[cfg(not(unix))]
        {
            true
        }
    })
}
