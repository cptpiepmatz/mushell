use std::{path::PathBuf, sync::LazyLock};

const PKG_VERSION: &str = env!("CARGO_PKG_VERSION");
const PKG_VERSION_MAJOR: &str = env!("CARGO_PKG_VERSION_MAJOR");
const PKG_VERSION_MINOR: &str = env!("CARGO_PKG_VERSION_MINOR");
const PKG_VERSION_PATCH: &str = env!("CARGO_PKG_VERSION_PATCH");

static OUT_DIR: LazyLock<PathBuf> =
    LazyLock::new(|| PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR set by cargo")));

fn main() {
    build_version();
}

fn build_version() {
    if PKG_VERSION.contains("-") || PKG_VERSION.contains("+") {
        println!(
            "cargo:warning=Package version `{PKG_VERSION}` is used as the ABI version, \
             but prerelease data and build metadata are not included; \
             the ABI version will be `{PKG_VERSION_MAJOR}.{PKG_VERSION_MINOR}.{PKG_VERSION_PATCH}`"
        );
    }

    let major: u64 = PKG_VERSION_MAJOR
        .parse()
        .expect("could not parse version major");
    let minor: u64 = PKG_VERSION_MINOR
        .parse()
        .expect("could not parse version minor");
    let patch: u64 = PKG_VERSION_PATCH
        .parse()
        .expect("could not parse version patch");

    let code = quote::quote! {
        pub const VERSION: CoreVersion = CoreVersion {
            major: #major,
            minor: #minor,
            patch: #patch,
        };
    };

    std::fs::write(OUT_DIR.join("version.rs"), code.to_string())
        .expect("could not write version code");
}
