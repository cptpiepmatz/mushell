#[unsafe(export_name = "MU_ABI_VERSION")]
pub static ABI_VERSION: mu_abi::version::CoreVersion = mu_abi::version::VERSION;

#[cfg(not(test))]
#[global_allocator]
static ALLOCATOR: mu_plugin::alloc::PluginAlloc = mu_plugin::alloc::PluginAlloc;

pub struct MathPlugin;
impl mu_protocol::plugin::PluginMetadata for MathPlugin {
    fn name(&self) -> &str {
        env!("CARGO_PKG_NAME")
    }

    fn description(&self) -> &str {
        env!("CARGO_PKG_DESCRIPTION")
    }

    fn version(&self) -> semver::Version {
        env!("CARGO_PKG_VERSION")
            .parse()
            .expect("cargo pkg version is valid semver")
    }
}
