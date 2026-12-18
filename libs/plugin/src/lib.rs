use std::sync::OnceLock;

pub mod alloc;

/// See [`PluginFields`] for usage and the field reference.
#[doc(inline)]
pub use mu_plugin_macros::plugin;

/// Field reference for [`plugin!`], including accepted values and defaults.
///
/// The macro defines a plugin's metadata and emits its ABI version export,
/// runtime initialization entry point, `mu_plugin_create` factory, and global
/// allocator. The plugin type and its behavior remain handwritten:
///
/// ```ignore
/// mu_plugin::plugin! {
///     plugin = MathPlugin,
/// }
///
/// pub struct MathPlugin;
///
/// impl mu_protocol::plugin::Plugin for MathPlugin {}
/// ```
///
/// Pass these fields as comma-separated `key = value` entries to the macro, not
/// as a struct literal. Only `plugin` is required. A trailing comma is allowed;
/// duplicate and unknown keys are rejected.
///
/// Each call to `mu_plugin_create` constructs a fresh plugin and wraps it in
/// the generated metadata type. Consuming ABI conversion boxes the plugin and
/// transfers its opaque instance pointer and vtable to the host. The host must
/// initialize the runtime first and destroy each instance through its vtable
/// before unloading the library.
///
/// The unit-valued fields are documentation anchors, not the macro's input types.
/// The macro uses them to provide hover documentation for its keys.
///
/// See [`mu_protocol::plugin::PluginMetadata`] for the metadata interface and
/// [`crate::alloc::PluginAlloc`] for the plugin allocator.
pub struct PluginFields {
    /// The handwritten plugin type.
    ///
    /// Required; must implement [`mu_protocol::plugin::Plugin`].
    /// The macro associates the generated metadata with this type;
    /// it does not generate the plugin or its implementation.
    /// Without [`create`](Self::create), the factory uses this type's name as a
    /// unit constructor. Non-unit types must supply a factory explicitly.
    pub plugin: (),

    /// The factory for constructing a plugin instance.
    ///
    /// Accepts a zero-argument callable returning the plugin type, for example
    /// `create = MathPlugin::new` or `create = || MathPlugin { state: 42 }`.
    /// If omitted, the plugin type must be a unit struct.
    pub create: (),

    /// An expression returning the plugin's name as `&str`.
    ///
    /// Defaults to the invoking package's `CARGO_PKG_NAME`.
    pub name: (),

    /// An expression returning the plugin's description as `&str`.
    ///
    /// Defaults to the invoking package's `CARGO_PKG_DESCRIPTION`.
    pub description: (),

    /// The plugin's version.
    ///
    /// Accepts an expression returning [`mu_protocol::Version`].
    /// Defaults to the invoking package's parsed `CARGO_PKG_VERSION`.
    pub version: (),

    /// The generated metadata type's identifier.
    ///
    /// Defaults to the plugin name in UpperCamelCase followed by `PluginMetadata`,
    /// for example `MathPluginMetadata` for `math`.
    /// Required when `name` is not a string literal.
    ///
    /// The macro implements [`mu_protocol::plugin::PluginMetadata`] and
    /// [`mu_protocol::plugin::PluginMetadataExport`] for this type.
    /// The generated struct owns a public `plugin` field and provides `new(plugin)`.
    pub metadata_ident: (),

    /// Whether to omit the generated metadata struct.
    ///
    /// Accepts a literal `true` or `false`, defaulting to `false`.
    /// Set to `true` to omit only the metadata struct definition. Define your own
    /// type with the identifier specified by [`metadata_ident`](Self::metadata_ident);
    /// the macro still implements the metadata trait for it. Metadata expressions
    /// can then access its fields through `self`.
    /// The custom type must own a `plugin` field of the supplied plugin type and
    /// provide `new(plugin)` to initialize itself for the exported factory.
    pub skip_metadata_struct: (),
}

static RUNTIME: OnceLock<mu_abi::Runtime> = OnceLock::new();

/// Installs the shared host runtime unless it is already installed.
///
/// # Safety
///
/// Callers must supply the shared host allocator, whose callbacks must remain
/// valid for as long as the plugin library can use them.
pub unsafe extern "C" fn init(runtime: mu_abi::Runtime) {
    let _ = RUNTIME.set(runtime);
}
