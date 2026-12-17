# Workspace tasks

Following [cargo-xtask](https://github.com/matklad/cargo-xtask), these tasks run
through a workspace-local Cargo alias. No additional tools need to be installed.

```sh
cargo xtask build           # all plugins and mu
cargo xtask build math      # only math
cargo xtask build math str  # only the selected packages
cargo xtask run             # all plugins and mu built before cargo run -p mu
cargo xtask run -- args     # arguments forwarded to mu
cargo xtask fmt             # rust and toml formatting across the workspace
```

`cargo xtask` lists the available commands. The small dispatcher forwards each
command to its own package under `xtask/commands/` via `cargo run`. Build and run
share plugin discovery and build handling through `xtask/shared`.

`cargo xtask fmt` formats Rust and TOML files. If `tombi` is installed on `PATH`,
it uses that to reduce first-time compilation. Otherwise, the required parts of
Tombi are compiled automatically.
The Rust toolchain must include the `rustfmt` component.

Plugins are workspace packages directly inside `plugins/`. 
Builds select each package explicitly with `-p`. 
Cargo's JSON artifact messages locate the plugin libraries, including when a
build is already up to date. 
Each library is copied alongside the original as `{crate}.nu.dll`, 
`{crate}.nu.so`, or `{crate}.nu.dylib`.
Cargo's original artifacts remain untouched.
Copies are only made after a successful build.

Plain `cargo build` does not run these tasks or create the renamed copies.
