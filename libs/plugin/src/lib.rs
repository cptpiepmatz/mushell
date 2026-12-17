use std::sync::OnceLock;

pub mod alloc;

#[doc = include_str!("../macros/src/plugin.rs.md")]
#[doc(inline)]
pub use mu_plugin_macros::plugin;

static RUNTIME: OnceLock<mu_abi::Runtime> = OnceLock::new();

#[unsafe(export_name = "mu_init")]
pub unsafe extern "C" fn init(runtime: mu_abi::Runtime) -> bool {
    RUNTIME.set(runtime).is_ok()
}
