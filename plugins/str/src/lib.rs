#[unsafe(export_name = "MU_ABI_VERSION")]
pub static ABI_VERSION: mu_abi::version::CoreVersion = mu_abi::version::VERSION;

#[cfg(not(test))]
#[global_allocator]
static ALLOCATOR: mu_plugin::alloc::PluginAlloc = mu_plugin::alloc::PluginAlloc;
