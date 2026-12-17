use std::error::Error;

use mu_abi::version::CoreVersion;
use mu_protocol::plugin::PluginMetadata;

use super::OpaquePlugin;

#[cfg(any(unix, windows))]
pub mod native;

/// A plugin whose ABI has been verified and whose runtime API is initialized.
pub struct LoadedPlugin {
    plugin: Box<dyn PluginInstance>,
}

impl LoadedPlugin {
    pub fn metadata(&self) -> &dyn PluginMetadata<Plugin = OpaquePlugin> {
        self.plugin.metadata()
    }
}

/// Backend-owned state for an initialized plugin.
///
/// Implementations retain any required native library or WASM runtime state.
/// Statically linked plugins need no library handle. Runtime-specific symbols and
/// pointers stay behind this interface.
///
/// Dropping the plugin releases its resources according to the backend's lifecycle
/// rules. Any future callable handles must also retain the resources they use.
pub trait PluginInstance {
    /// Returns metadata validated during loading.
    ///
    /// Backends with fallible metadata access, such as WASM, must copy the metadata
    /// into host-owned storage before returning the loaded plugin.
    fn metadata(&self) -> &dyn PluginMetadata<Plugin = OpaquePlugin>;
}

/// An opened artifact that has not yet been accepted as a plugin.
///
/// Opening must not call plugin APIs. Reading `MU_ABI_VERSION` is the only plugin
/// interaction permitted before the engine has checked compatibility.
pub trait PluginCandidate {
    type Plugin: PluginInstance + 'static;
    type Error: Error + 'static;

    /// Reads the ABI version without using the plugin allocator or runtime API.
    ///
    /// Missing or malformed version exports must produce an error.
    fn abi_version(&mut self) -> Result<CoreVersion, Self::Error>;

    /// Passes the runtime API to the plugin before accessing any other plugin API.
    ///
    /// The engine calls this only after verifying an exact ABI version match.
    /// Implementations must require initialization to succeed (`mu_init` returning
    /// `true` for the native ABI) before reading metadata or invoking other APIs.
    /// WASM backends must adapt the runtime API to their memory and calling model.
    /// Failure must release the candidate's resources.
    ///
    /// # Safety
    ///
    /// The caller must have read this candidate's ABI version and verified that it
    /// exactly matches the host's version before calling this method.
    unsafe fn initialize(self, runtime: mu_abi::Runtime) -> Result<Self::Plugin, Self::Error>;
}

/// Opens plugin artifacts from a backend-specific source.
///
/// A source identifies or contains plugin code; it does not prescribe how that code
/// is linked. Backends may dynamically link a library, instantiate a WASM module,
/// or initialize a plugin statically linked into the executable.
///
/// Neither loaders nor loaded plugins are required to be `Send` or `Sync`, allowing
/// backends with thread-affine runtime state.
///
/// This interface does not itself provide sandboxing or make native code trusted.
/// Native constructors and WASM start functions may execute during opening;
/// plugin artifacts must not use the runtime API from these automatic hooks.
pub trait PluginLoader {
    /// The input accepted by this backend.
    ///
    /// For example, `Path` for a native library, `[u8]` for an embedded WASM module,
    /// or a registration entry for a statically linked plugin. A backend supporting
    /// multiple source forms can represent them with an enum.
    type Source: ?Sized;
    type Candidate: PluginCandidate<Error = Self::Error>;
    type Error: Error + 'static;

    /// Opens an artifact without assuming that it implements the plugin ABI.
    ///
    /// Discovery happens before this call. The candidate must retain its resources
    /// independently of these borrows of the loader and source. Opening failures
    /// must release partially acquired resources.
    ///
    /// # Safety
    ///
    /// The source must satisfy the backend's documented code-execution and ABI
    /// representation requirements. Version checking establishes compatibility,
    /// not the safety of arbitrary executable code.
    unsafe fn open(&mut self, source: &Self::Source) -> Result<Self::Candidate, Self::Error>;
}

/// A failure to open, verify, or initialize a plugin.
#[derive(Debug, thiserror::Error)]
pub enum LoadError<E> {
    #[error("plugin loading failed: {0}")]
    Backend(#[source] E),

    #[error("plugin ABI version {plugin:?} does not match host {host:?}")]
    AbiMismatch {
        host: CoreVersion,
        plugin: CoreVersion,
    },
}

/// Opens, verifies, and initializes a plugin, blocking until it is ready to use.
///
/// An artifact becomes a [`LoadedPlugin`] only after its ABI version exactly
/// matches the host and it has successfully accepted the host's runtime API.
///
/// # Safety
///
/// The source must satisfy the loader's [`PluginLoader::open`] safety requirements.
pub unsafe fn load<L: PluginLoader + ?Sized>(
    loader: &mut L,
    source: &L::Source,
) -> Result<LoadedPlugin, LoadError<L::Error>> {
    // SAFETY: the caller guarantees the loader's opening requirements for this source
    let mut candidate = unsafe { loader.open(source) }.map_err(LoadError::Backend)?;
    let plugin = candidate.abi_version().map_err(LoadError::Backend)?;
    let host = mu_abi::version::VERSION;
    if plugin != host {
        return Err(LoadError::AbiMismatch { host, plugin });
    }

    // SAFETY: this candidate's ABI version was read and exactly matched the host above
    let plugin = unsafe { candidate.initialize(super::runtime()) }.map_err(LoadError::Backend)?;
    Ok(LoadedPlugin {
        plugin: Box::new(plugin),
    })
}
