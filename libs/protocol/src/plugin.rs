pub trait PluginMetadata {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn version(&self) -> crate::Version;
}

/// Reserved for metadata conversion failures; conversion is currently infallible.
pub enum PluginMetadataError {}

pub trait PluginMetadataExt: PluginMetadata {
    fn as_abi_plugin_metadata(&self)
    -> Result<mu_abi::plugin::PluginMetadata, PluginMetadataError>;
}

impl<P: PluginMetadata + ?Sized> PluginMetadataExt for P {
    fn as_abi_plugin_metadata(
        &self,
    ) -> Result<mu_abi::plugin::PluginMetadata, PluginMetadataError> {
        Ok(mu_abi::plugin::PluginMetadata {
            name: self.name().to_owned().into(),
            description: self.description().to_owned().into(),
            version: self.version().into(),
        })
    }
}

pub trait Plugin {
    type Metadata: PluginMetadata;

    fn metadata(&self) -> &Self::Metadata;

    // TODO: add lifecycle hooks in the future
}

pub enum PluginError {
    Metadata(PluginMetadataError),
}

pub trait PluginExt: Plugin {
    fn as_abi_plugin(&self) -> Result<mu_abi::plugin::Plugin, PluginError>;
}

impl<P: Plugin + ?Sized> PluginExt for P {
    fn as_abi_plugin(&self) -> Result<mu_abi::plugin::Plugin, PluginError> {
        Ok(mu_abi::plugin::Plugin {
            metadata: self
                .metadata()
                .as_abi_plugin_metadata()
                .map_err(PluginError::Metadata)?,
        })
    }
}
