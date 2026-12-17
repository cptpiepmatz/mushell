use crate::String;
use crate::version::Version;

#[repr(C)]
pub struct PluginMetadata {
    pub name: String,
    pub description: String,
    pub version: Version,
}

#[repr(C)]
pub struct Plugin {
    pub metadata: PluginMetadata,
}
