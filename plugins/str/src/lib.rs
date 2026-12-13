#[cfg(not(test))]
#[global_allocator]
static ALLOCATOR: mu_plugin::alloc::PluginAlloc = mu_plugin::alloc::PluginAlloc;
