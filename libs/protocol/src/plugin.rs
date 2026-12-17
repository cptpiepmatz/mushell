use std::ffi::{CString, NulError};

pub trait PluginMetadata {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn version(&self) -> crate::Version;
}

pub enum PluginMetadataError {
    InvalidName(NulError),
    InvalidDescription(NulError),
}

pub trait PluginMetadataExt: PluginMetadata {
    fn as_abi_plugin_metadata(&self)
    -> Result<mu_abi::plugin::PluginMetadata, PluginMetadataError>;
}

impl<P: PluginMetadata + ?Sized> PluginMetadataExt for P {
    fn as_abi_plugin_metadata(
        &self,
    ) -> Result<mu_abi::plugin::PluginMetadata, PluginMetadataError> {
        Ok(mu_abi::plugin::PluginMetadata {
            name: CString::new(self.name()).map_err(PluginMetadataError::InvalidName)?,
            description: CString::new(self.description())
                .map_err(PluginMetadataError::InvalidDescription)?,
            version: self.version().into(),
        })
    }
}

pub trait Plugin {
    type Metadata: PluginMetadata;

    // TODO: add lifecycle hooks in the future
}
