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
use lexopt::prelude::*;
use nu_ansi_term::{Color, Style};

static CARGO: LazyLock<OsString> =
    LazyLock::new(|| env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));

static ROOT: LazyLock<PathBuf> = LazyLock::new(|| {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("manifest dir has")
        .to_path_buf()
});

struct Streams<T> {
    stdout: T,
    stderr: T,
}

impl<T> Streams<T> {
    fn map<U>(&self, mut f: impl FnMut(&T) -> U) -> Streams<U> {
        Streams {
            stdout: f(&self.stdout),
            stderr: f(&self.stderr),
        }
    }
}

static COLOR_ENABLED: LazyLock<Streams<bool>> = LazyLock::new(|| {
    let terminals = Streams {
        stdout: io::stdout().is_terminal(),
        stderr: io::stderr().is_terminal(),
    };
    let color = env::var("CARGO_TERM_COLOR");
    let no_color = env::var_os("NO_COLOR").is_some();
    terminals.map(|terminal| match color.as_deref() {
        Ok("always") => true,
        Ok("never") => false,
        _ => *terminal && !no_color,
    })
});

static HELP_STYLES: LazyLock<Streams<(Style, Style)>> = LazyLock::new(|| {
    COLOR_ENABLED.map(|enabled| match *enabled {
        true => (Color::LightGreen.bold(), Color::Cyan.bold()),
        false => (Style::new(), Style::new()),
    })
});

static USAGE: LazyLock<Streams<String>> = LazyLock::new(|| {
    HELP_STYLES.map(|(heading, literal)| {
        indoc::formatdoc! {"
            {heading} {build} [PACKAGE ...]
                   {run} [-- ARGS ...]
                   {fmt}
            ",
            heading = heading.paint("Usage:"),
            build = literal.paint("cargo xtask build"),
            run = literal.paint("cargo xtask run"),
            fmt = literal.paint("cargo xtask fmt"),
        }
    })
});

fn main() {
    if let Err(error) = task() {
        eprintln!("{error:#}");
        std::process::exit(1);
    }
}

fn help_and_exit(exit_code: i32) -> ! {
    match exit_code {
        0 => print!("{}", USAGE.stdout),
        _ => eprint!("{}", USAGE.stderr),
    }

    std::process::exit(exit_code);
}

fn task() -> Result<()> {
    let mut args = lexopt::Parser::from_env();
    match args.next()? {
        Some(Value(task)) => match task.to_str() {
            Some("build") => build(args),
            Some("run") => run(args),
            Some("fmt") => fmt(args),
            _ => Err(Value(task).unexpected().into()),
        },
        Some(Short('h') | Long("help")) => help_and_exit(0),
        Some(arg) => Err(arg.unexpected().into()),
        None => help_and_exit(1),
    }
}

fn build(mut args: lexopt::Parser) -> Result<()> {
    let mut requested = Vec::new();
    while let Some(arg) = args.next()? {
        match arg {
            Value(package) => requested.push(package.string()?),
            Short('h') | Long("help") => help_and_exit(0),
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
    let packages = match requested.is_empty() {
        true => packages,
        false => requested,
    };
    build_packages(&packages, &plugins)
}

fn run(mut args: lexopt::Parser) -> Result<()> {
    let mut run_args = Vec::new();
    while let Some(arg) = args.next()? {
        match arg {
            Value(value) => run_args.push(value),
            Short('h') | Long("help") => help_and_exit(0),
            arg => return Err(arg.unexpected().into()),
        }
    }
    let plugins = plugins()?;
    build_packages(&all_packages(&plugins), &plugins)?;
    cargo()
        .args(["run", "-p", "mu", "--"])
        .args(run_args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .context("failed to start cargo run")?;
    Ok(())
}

fn fmt(mut args: lexopt::Parser) -> Result<()> {
    if let Some(arg) = args.next()? {
        match arg {
            Short('h') | Long("help") => help_and_exit(0),
            arg => return Err(arg.unexpected().into()),
        }
    }
    let status = cargo()
        .args(["fmt", "--all"])
        .status()
        .context("failed to start cargo fmt")?;
    ensure!(status.success(), "cargo fmt failed: {status}");

    // configuration resolved relative to the process's working directory
    env::set_current_dir(ROOT.deref()).context("failed to enter workspace root")?;
    let mut paths = smol::block_on(tombi_glob::WalkDir::new(ROOT.deref()).walk())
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

fn all_packages(plugins: &[Plugin]) -> Vec<String> {
    plugins
        .iter()
        .map(|plugin| plugin.name.clone())
        .chain(["mu".into()])
        .collect()
}

fn cargo() -> Command {
    let mut command = Command::new(CARGO.deref());
    command.current_dir(ROOT.deref());
    command
}

struct Plugin {
    name: String,
    id: PackageId,
}

fn plugins() -> Result<Vec<Plugin>> {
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

fn build_packages(packages: &[String], plugins: &[Plugin]) -> Result<()> {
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
        let (style, _) = HELP_STYLES.stderr;
        eprintln!(
            "{} `{}` to `{}`",
            style.paint(format!("{:>12}", "Copied")),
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
