use anyhow::{Context, Result, ensure};
use lexopt::prelude::*;
use xtask_shared::{ROOT, cargo};

fn main() {
    xtask_shared::main(task);
}

fn task() -> Result<()> {
    let mut args = lexopt::Parser::from_env();
    if let Some(arg) = args.next()? {
        match arg {
            Short('h') | Long("help") => {
                println!("Usage: cargo xtask fmt");
                return Ok(());
            }
            arg => return Err(arg.unexpected().into()),
        }
    }
    let status = cargo()
        .args(["fmt", "--all"])
        .status()
        .context("failed to start cargo fmt")?;
    ensure!(status.success(), "cargo fmt failed: {status}");
    format_toml()
}

#[cfg(not(feature = "build-tombi"))]
fn format_toml() -> Result<()> {
    use std::io::{self, Write};

    let output = std::process::Command::new("tombi")
        .arg("format")
        .current_dir(&*ROOT)
        .output()
        .context("failed to start tombi; use cargo xtask fmt to enable the library fallback")?;
    if !output.status.success() {
        io::stdout().write_all(&output.stdout)?;
        io::stderr().write_all(&output.stderr)?;
        anyhow::bail!("tombi format failed: {}", output.status);
    }
    Ok(())
}

#[cfg(feature = "build-tombi")]
fn format_toml() -> Result<()> {
    use std::{env, fs};

    // configuration resolved relative to the process's working directory
    env::set_current_dir(&*ROOT).context("failed to enter workspace root")?;
    let mut paths = smol::block_on(tombi_glob::WalkDir::new(&*ROOT).walk())
        .context("failed to discover TOML files")?;
    paths.sort();
    let mut failed = false;
    for path in &paths {
        let source = fs::read_to_string(path)
            .with_context(|| format!("failed to read `{}`", path.display()))?;
        let result = tombi_lib::format_sync(
            source.clone(),
            path.to_string_lossy().into_owned(),
            tombi_lib::Options::default(),
        )
        .with_context(|| format!("failed to format `{}`", path.display()))?;
        for diagnostic in &result.diagnostics {
            eprintln!(
                "{}: {}: {}",
                path.display(),
                diagnostic.code(),
                diagnostic.message()
            );
        }
        match result.formatted {
            Some(formatted) if formatted != source => fs::write(path, formatted)
                .with_context(|| format!("failed to write `{}`", path.display()))?,
            Some(_) => {}
            None => failed = true,
        }
    }
    ensure!(!failed, "TOML formatting failed");
    Ok(())
}
