pub mod alloc;
pub mod loader;

pub use loader::{LoadError, LoadedPlugin, PluginCandidate, PluginInstance, PluginLoader, load};

pub fn runtime() -> mu_abi::Runtime {
    mu_abi::Runtime {
        alloc: alloc::ALLOC,
    }
}
