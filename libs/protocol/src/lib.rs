//! Shared Rust types and methods built on top of [`mu_abi`].
//!
//! Higher-level crates build on this crate; FFI consumers need only `mu-abi`.

pub mod plugin;

pub use semver::Version;
