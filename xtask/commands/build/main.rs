use anyhow::{Result, ensure};
use lexopt::prelude::*;
use xtask_shared::{all_packages, build_packages, plugins};

fn main() {
    xtask_shared::main(task);
}

fn task() -> Result<()> {
    let mut args = lexopt::Parser::from_env();
    let mut requested = Vec::new();
    while let Some(arg) = args.next()? {
        match arg {
            Value(package) => requested.push(package.string()?),
            Short('h') | Long("help") => {
                println!("Usage: cargo xtask build [PACKAGE ...]");
                return Ok(());
            }
            arg => return Err(arg.unexpected().into()),
        }
    }
    let plugins = plugins()?;
    let packages = all_packages(&plugins);
    for package in &requested {
        ensure!(
            packages.contains(package),
            "unknown package {package:?}; expected {}",
            packages.join(", ")
        );
    }
    let packages = if requested.is_empty() {
        packages
    } else {
        requested
    };
    build_packages(&packages, &plugins)
}
