use core::ffi::c_void;

pub trait PluginMetadata {
    type Plugin: Plugin;

    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn version(&self) -> crate::Version;
}

/// Plugin-side metadata that owns an instance ready for export.
pub trait PluginMetadataExport: PluginMetadata + Sized {
    fn into_plugin(self) -> Self::Plugin;
}

pub trait PluginMetadataExt: PluginMetadataExport {
    fn into_abi_plugin_metadata(self) -> mu_abi::plugin::PluginMetadata;
}

impl<P: PluginMetadataExport> PluginMetadataExt for P {
    fn into_abi_plugin_metadata(self) -> mu_abi::plugin::PluginMetadata {
        let name = self.name().to_owned().into();
        let description = self.description().to_owned().into();
        let version = self.version().into();
        let plugin = Box::new(self.into_plugin());

        mu_abi::plugin::PluginMetadata {
            name,
            description,
            version,
            instance: Box::into_raw(plugin).cast(),
            vtable: plugin_vtable::<Self::Plugin>(),
        }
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
