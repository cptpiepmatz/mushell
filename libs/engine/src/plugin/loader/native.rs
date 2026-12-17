//! Native shared-library loading for Windows, Linux, and macOS using `libloading`.
//!
//! The backend retains the library handle for the lifetime of the plugin.

use std::ffi::c_void;
use std::path::Path;

use libloading::Library;
use mu_abi::version::CoreVersion;
use mu_protocol::plugin::PluginMetadata;

use crate::plugin::OpaquePlugin;

use super::{PluginCandidate, PluginInstance, PluginLoader};

/// Loads trusted native plugin libraries through the operating system's linker.
#[non_exhaustive]
#[derive(Default)]
pub struct NativeLoader;

impl NativeLoader {
    /// Creates a native library loader without opening any libraries.
    pub fn new() -> Self {
        Self
    }
}

/// A library whose plugin ABI has not yet been accepted.
pub struct NativeCandidate {
    library: Library,
}

/// An initialized native plugin that keeps its library loaded.
pub struct NativePlugin {
    name: String,
    description: String,
    version: mu_protocol::Version,
    _instance: NativeInstance,
}

struct NativeInstance {
    instance: *mut c_void,
    vtable: *const mu_abi::plugin::PluginVTable,
    _library: Library,
}

impl Drop for NativeInstance {
    fn drop(&mut self) {
        // the metadata export transfers a live instance and its matching vtable
        // the library stays loaded until after this destructor returns
        unsafe { ((*self.vtable).destroy)(self.instance) };
    }
}

/// A failure to open or initialize a native plugin library.
#[derive(Debug, thiserror::Error)]
pub enum NativeLoadError {
    #[error("could not open native plugin library")]
    Open(#[source] libloading::Error),

    #[error("could not resolve plugin export {name}")]
    Export {
        name: &'static str,
        #[source]
        source: libloading::Error,
    },

    #[error("plugin rejected runtime initialization")]
    InitializationRejected,

    #[error("plugin metadata contains an invalid semantic version: {0:?}")]
    MetadataVersion(mu_abi::version::ParseVersionError),
}

impl PluginLoader for NativeLoader {
    type Source = Path;
    type Candidate = NativeCandidate;
    type Error = NativeLoadError;

    /// # Safety
    ///
    /// The library and its dependencies must have safe initialization and
    /// termination routines. If exported, `MU_ABI_VERSION` must be a readable,
    /// correctly aligned `CoreVersion` static, even when its value is incompatible.
    /// Libraries advertising the host's version must uphold the plugin ABI,
    /// including initialization and resource lifetime requirements.
    unsafe fn open(&mut self, source: &Path) -> Result<Self::Candidate, Self::Error> {
        // SAFETY: the caller guarantees safe initialization
        // and termination routines for this library and its dependencies
        let library = unsafe { Library::new(source) }.map_err(NativeLoadError::Open)?;
        Ok(NativeCandidate { library })
    }
}

impl PluginCandidate for NativeCandidate {
    type Plugin = NativePlugin;
    type Error = NativeLoadError;

    fn abi_version(&mut self) -> Result<CoreVersion, Self::Error> {
        // SAFETY: NativeLoader::open requires any MU_ABI_VERSION export to have
        // the layout and type of a CoreVersion static
        let version = unsafe { self.library.get::<*const CoreVersion>(b"MU_ABI_VERSION\0") }
            .map_err(|source| NativeLoadError::Export {
                name: "MU_ABI_VERSION",
                source,
            })?;
        // SAFETY: NativeLoader::open guarantees a readable, correctly aligned static;
        // the symbol's borrow keeps the library loaded throughout this read
        Ok(unsafe { **version })
    }

    unsafe fn initialize(self, runtime: mu_abi::Runtime) -> Result<Self::Plugin, Self::Error> {
        // SAFETY: the caller has checked the ABI version before initialization, and
        // NativeLoader::open requires matching libraries to export mu_abi::Init
        let init = unsafe { self.library.get::<mu_abi::Init>(b"mu_init\0") }.map_err(|source| {
            NativeLoadError::Export {
                name: "mu_init",
                source,
            }
        })?;
        // SAFETY: NativeLoader::open requires mu_init to uphold the declared ABI;
        // the library is still loaded and this is the first plugin API call,
        // supplying the runtime before any other plugin API can use it
        if !unsafe { init(runtime) } {
            return Err(NativeLoadError::InitializationRejected);
        }

        // the verified library must export the metadata factory with this ABI
        let metadata = unsafe {
            self.library
                .get::<mu_abi::plugin::GetMetadata>(b"mu_plugin_metadata\0")
        }
        .map_err(|source| NativeLoadError::Export {
            name: "mu_plugin_metadata",
            source,
        })?;
        // runtime initialization succeeded and the library remains loaded
        let metadata = unsafe { metadata() };
        let instance = NativeInstance {
            instance: metadata.instance,
            vtable: metadata.vtable,
            _library: self.library,
        };
        // the instance guard also releases the plugin if version validation fails
        let version = metadata
            .version
            .try_into()
            .map_err(NativeLoadError::MetadataVersion)?;

        Ok(NativePlugin {
            name: metadata.name.into(),
            description: metadata.description.into(),
            version,
            _instance: instance,
        })
    }
}

impl PluginInstance for NativePlugin {
    fn metadata(&self) -> &dyn PluginMetadata<Plugin = OpaquePlugin> {
        self
    }
}

impl PluginMetadata for NativePlugin {
    type Plugin = OpaquePlugin;

    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        &self.description
    }

    fn version(&self) -> mu_protocol::Version {
        self.version.clone()
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{NativeLoader, PluginCandidate, PluginInstance, PluginLoader};

    #[test]
    fn loaded_math_plugin() {
        let executable = std::env::current_exe().expect("test executable path is available");
        let target_dir = executable
            .ancestors()
            .find(|path| {
                matches!(
                    path.file_name().and_then(|name| name.to_str()),
                    Some("deps" | "build")
                )
            })
            .and_then(Path::parent)
            .expect("test executable is inside the target profile's deps or build directory");
        let path = target_dir.join(format!("math.nu.{}", std::env::consts::DLL_EXTENSION));
        assert!(
            path.is_file(),
            "math plugin is unavailable at {}; run `cargo xtask build math` first",
            path.display()
        );

        let mut loader = NativeLoader::new();
        // SAFETY: this artifact is the workspace's math plugin, built with the plugin ABI
        let mut candidate = unsafe { loader.open(&path) }.expect("math plugin opens successfully");
        assert_eq!(
            candidate
                .abi_version()
                .expect("math plugin exports its ABI version"),
            mu_abi::version::VERSION
        );

        // SAFETY: the math plugin's ABI version was verified against the host above
        let plugin = unsafe { candidate.initialize(crate::plugin::runtime()) }
            .expect("math plugin accepts the runtime API");
        let metadata = plugin.metadata();
        assert_eq!(metadata.name(), "math");
        assert_eq!(metadata.description(), "");
        assert_eq!(
            metadata.version(),
            env!("CARGO_PKG_VERSION")
                .parse::<mu_protocol::Version>()
                .expect("workspace version is valid semver")
        );
    }
}
