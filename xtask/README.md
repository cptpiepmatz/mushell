# Workspace tasks

Following [cargo-xtask](https://github.com/matklad/cargo-xtask), these tasks run
through a workspace-local Cargo alias. No additional tools need to be installed.

```sh
cargo xtask build           # Build all modules and mu
cargo xtask build math      # Build only math
cargo xtask build math str  # Build only the selected packages
cargo xtask run             # Build all modules and mu, then cargo run -p mu
cargo xtask run -- args     # Forward arguments to mu
```

Modules are workspace packages directly inside `modules/`. 
Builds select each package explicitly with `-p`. 
Cargo's JSON artifact messages locate the module libraries, including when a
build is already up to date. 
Each library is copied alongside the original as `{crate}.nu.dll`, 
`{crate}.nu.so`, or `{crate}.nu.dylib`.
Cargo's original artifacts remain untouched.
Copies are only made after a successful build.

Plain `cargo build` does not run these tasks or create the renamed copies.
