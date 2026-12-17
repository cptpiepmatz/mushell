use std::{
    collections::HashSet,
    env,
    ffi::OsString,
    fs,
    io::{self, BufReader, IsTerminal},
    ops::Deref,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::LazyLock,
};

use anyhow::{Context, Result, ensure};
use cargo_metadata::{Message, MetadataCommand, PackageId};
use nu_ansi_term::{Color, Style};

static CARGO: LazyLock<OsString> =
    LazyLock::new(|| env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));

pub static ROOT: LazyLock<PathBuf> = LazyLock::new(|| {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("shared crate is inside xtask")
        .to_path_buf()
});

static COPY_STYLE: LazyLock<Style> = LazyLock::new(|| {
    let enabled = match env::var("CARGO_TERM_COLOR").as_deref() {
        Ok("always") => true,
        Ok("never") => false,
        _ => io::stderr().is_terminal() && env::var_os("NO_COLOR").is_none(),
    };
    if enabled {
        Color::LightGreen.bold()
    } else {
        Style::new()
    }
});

pub fn main(task: impl FnOnce() -> Result<()>) {
    if let Err(error) = task() {
        eprintln!("{error:#}");
        std::process::exit(1);
    }
}

pub fn all_packages(plugins: &[Plugin]) -> Vec<String> {
    plugins
        .iter()
        .map(|plugin| plugin.name.clone())
        .chain(["mu".into()])
        .collect()
}

pub fn cargo() -> Command {
    let mut command = Command::new(CARGO.deref());
    command.current_dir(ROOT.deref());
    command
}

pub struct Plugin {
    name: String,
    id: PackageId,
}

pub fn plugins() -> Result<Vec<Plugin>> {
    let metadata = MetadataCommand::new()
        .cargo_path(CARGO.deref())
        .current_dir(ROOT.deref())
        .no_deps()
        .exec()
        .context("failed to get Cargo metadata")?;
    let plugin_dir = ROOT.join("plugins");
    let mut plugins = Vec::new();
    for package in metadata.packages {
        let manifest = package.manifest_path.as_std_path();
        if manifest.parent().and_then(Path::parent) == Some(plugin_dir.as_path()) {
            plugins.push(Plugin {
                name: package.name.to_string(),
                id: package.id,
            });
        }
    }
    plugins.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(plugins)
}

pub fn build_packages(packages: &[String], plugins: &[Plugin]) -> Result<()> {
    let mut command = cargo();
    command.args(["build", "--message-format=json-render-diagnostics"]);
    for package in packages {
        command.args(["-p", package]);
    }
    let mut child = command
        .stdout(Stdio::piped())
        .spawn()
        .context("failed to start cargo build")?;
    let stdout = child.stdout.take().context("missing Cargo stdout")?;
    let selected: HashSet<&PackageId> = plugins
        .iter()
        .filter(|plugin| packages.contains(&plugin.name))
        .map(|plugin| &plugin.id)
        .collect();
    let artifacts = (|| -> Result<Vec<(PathBuf, PathBuf)>> {
        let mut artifacts = Vec::new();
        for message in Message::parse_stream(BufReader::new(stdout)) {
            let Message::CompilerArtifact(artifact) =
                message.context("failed to read Cargo artifact message")?
            else {
                continue;
            };
            if !selected.contains(&artifact.package_id) {
                continue;
            }
            for file in artifact.filenames {
                let source = file.into_std_path_buf();
                if let Some(destination) = plugin_path(&source, &artifact.target.name) {
                    artifacts.push((source, destination));
                }
            }
        }
        Ok(artifacts)
    })();
    let status = child.wait().context("failed to wait for cargo build")?;
    ensure!(status.success(), "cargo build failed: {status}");
    for (source, destination) in artifacts? {
        fs::copy(&source, &destination).with_context(|| {
            format!(
                "failed to copy `{}` to `{}`",
                source.display(),
                destination.display()
            )
        })?;
        eprintln!(
            "{} `{}` to `{}`",
            COPY_STYLE.paint(format!("{:>12}", "Copied")),
            source
                .strip_prefix(ROOT.deref())
                .unwrap_or(&source)
                .display(),
            destination
                .strip_prefix(ROOT.deref())
                .unwrap_or(&destination)
                .display()
        );
    }
    Ok(())
}

fn plugin_path(source: &Path, name: &str) -> Option<PathBuf> {
    let extension = source.extension()?.to_str()?;
    match extension {
        "dll" | "so" | "dylib" => Some(source.with_file_name(format!("{name}.nu.{extension}"))),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_shared_libraries() {
        for (source, expected) in [
            ("target/debug/math.dll", "target/debug/math.nu.dll"),
            ("target/debug/libmath.so", "target/debug/math.nu.so"),
            ("target/debug/libmath.dylib", "target/debug/math.nu.dylib"),
        ] {
            assert_eq!(
                plugin_path(Path::new(source), "math"),
                Some(PathBuf::from(expected))
            );
        }
    }

    #[test]
    fn ignores_auxiliary_artifacts() {
        for source in [
            "math.dll.lib",
            "math.dll.exp",
            "math.pdb",
            "libmath.rlib",
            "math",
        ] {
            assert_eq!(plugin_path(Path::new(source), "math"), None);
        }
    }
}
