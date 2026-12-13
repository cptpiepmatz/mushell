use std::{ffi::CString, path::PathBuf, sync::LazyLock};

static OUT_DIR: LazyLock<PathBuf> =
    LazyLock::new(|| PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR set by cargo")));

fn main() {
    build_version();
}

fn build_version() {
    let major: usize = env!("CARGO_PKG_VERSION_MAJOR")
        .parse()
        .expect("could not parse version major");
    let minor: usize = env!("CARGO_PKG_VERSION_MINOR")
        .parse()
        .expect("could not parse version minor");
    let patch: usize = env!("CARGO_PKG_VERSION_PATCH")
        .parse()
        .expect("could not parse version patch");
    let pre: CString = env!("CARGO_PKG_VERSION_PRE")
        .parse()
        .expect("could not parse version pre");

    let code = quote::quote! {
        pub const VERSION: Version = Version {
            major: #major,
            minor: #minor,
            patch: #patch,
            pre: #pre
        };
    };

    std::fs::write(OUT_DIR.join("version.rs"), code.to_string())
        .expect("could not write version code");
}
