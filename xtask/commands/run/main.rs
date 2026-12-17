use anyhow::{Context, Result, ensure};
use lexopt::prelude::*;
use xtask_shared::{all_packages, build_packages, cargo, plugins};

fn main() {
    xtask_shared::main(task);
}

fn task() -> Result<()> {
    let mut args = lexopt::Parser::from_env();
    let mut run_args = Vec::new();
    while let Some(arg) = args.next()? {
        match arg {
            Value(value) => run_args.push(value),
            Short('h') | Long("help") => {
                println!("Usage: cargo xtask run [-- ARGS ...]");
                return Ok(());
            }
            arg => return Err(arg.unexpected().into()),
        }
    }
    let plugins = plugins()?;
    build_packages(&all_packages(&plugins), &plugins)?;
    let status = cargo()
        .args(["run", "-p", "mu", "--"])
        .args(run_args)
        .status()
        .context("failed to start cargo run")?;
    ensure!(status.success(), "cargo run failed: {status}");
    Ok(())
}
