pub mod alloc;
pub mod loader;

pub use loader::{LoadError, LoadedPlugin, PluginCandidate, PluginInstance, PluginLoader, load};

/// A plugin whose concrete implementation is hidden behind the host's ABI boundary.
pub struct OpaquePlugin;

impl mu_protocol::plugin::Plugin for OpaquePlugin {}

pub fn runtime() -> mu_abi::Runtime {
    mu_abi::Runtime {
        alloc: alloc::ALLOC,
    }
}
