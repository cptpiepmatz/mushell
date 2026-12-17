use core::ffi::c_void;

pub trait PluginMetadata {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn version(&self) -> crate::Version;
}

/// Plugin-side metadata that owns an instance ready for export.
pub trait PluginMetadataExport: PluginMetadata + Sized {
    type Plugin: Plugin;

    fn into_plugin(self) -> Self::Plugin;
}

pub fn into_abi_plugin_export<M: PluginMetadataExport>(
    metadata: M,
) -> mu_abi::plugin::PluginExport {
    let name = metadata.name().to_owned().into();
    let description = metadata.description().to_owned().into();
    let version = metadata.version().into();
    let plugin = Box::new(metadata.into_plugin());

    mu_abi::plugin::PluginExport {
        name,
        description,
        version,
        instance: Box::into_raw(plugin).cast(),
        vtable: plugin_vtable::<M::Plugin>(),
    }
}

pub trait Plugin: 'static {
    // TODO: add lifecycle hooks in the future
}

fn plugin_vtable<P: Plugin>() -> &'static mu_abi::plugin::PluginVTable {
    &mu_abi::plugin::PluginVTable {
        destroy: destroy_plugin::<P>,
    }
}

unsafe extern "C" fn destroy_plugin<P: Plugin>(instance: *mut c_void) {
    // the vtable contract requires the live pointer transferred by Box::into_raw
    drop(unsafe { Box::from_raw(instance.cast::<P>()) });
}
