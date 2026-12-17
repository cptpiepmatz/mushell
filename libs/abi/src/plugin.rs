use core::ffi::c_void;

use crate::String;
use crate::version::Version;

/// Owned metadata and an opaque plugin instance transferred to the host.
///
/// The host must call `vtable.destroy(instance)` exactly once before unloading the
/// plugin library. Dropping this struct releases its strings, not the instance.
#[repr(C)]
pub struct PluginMetadata {
    pub name: String,
    pub description: String,
    pub version: Version,
    pub instance: *mut c_void,
    pub vtable: *const PluginVTable,
}

/// Operations implemented inside the plugin library for its concrete instance type.
#[repr(C)]
pub struct PluginVTable {
    /// Releases the instance through the plugin's allocator and concrete destructor.
    ///
    /// The pointer must be a live instance created with this vtable. It must not be
    /// used after destruction, and the library must remain loaded during this call.
    pub destroy: unsafe extern "C" fn(instance: *mut c_void),
}

/// Creates and transfers a fresh plugin instance after successful runtime initialization.
pub type GetMetadata = unsafe extern "C" fn() -> PluginMetadata;

unsafe extern "C" {
    /// Creates metadata and transfers ownership of its plugin instance to the caller.
    ///
    /// # Safety
    ///
    /// Runtime initialization must have succeeded. The caller must destroy the
    /// instance exactly once through its vtable before unloading the library.
    #[link_name = "mu_plugin_metadata"]
    pub unsafe fn metadata() -> PluginMetadata;
}
