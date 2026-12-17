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

`cargo xtask fmt` runs `cargo fmt --all` and formats TOML files using Tombi's
library API, without requiring the `tombi` executable. TOML discovery uses
`tombi-glob`, respecting repository ignore files, and formatting uses `tombi.toml`.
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
