Defines a plugin and emits its metadata struct, metadata trait implementation,
ABI version export, and global allocator.

The macro generates a public unit struct named `{Name}PluginMetadata` (or the
identifier supplied by `metadata_ident`) and implements
[`mu_protocol::plugin::PluginMetadata`] for it. The implementation's `name`,
`description`, and `version` methods return the supplied metadata expressions or
their Cargo package defaults. Construct a metadata instance using the generated
struct's name, for example `let metadata = MyPluginMetadata;`.

With `skip_metadata_struct = true`, only the struct definition is omitted. Define
your own type with the metadata identifier; the macro still implements the trait
for it, and metadata expressions can access its fields through `self`.

Accepts comma-separated `key = expression` metadata entries:

- `name`: defaults to the invoking package's `CARGO_PKG_NAME`.
- `description`: an expression returning `&str`, defaulting to `CARGO_PKG_DESCRIPTION`.
- `version`: an expression returning [`mu_protocol::Version`], defaulting to the parsed
  `CARGO_PKG_VERSION`.
- `metadata_ident`: overrides the metadata type identifier, for example
  `metadata_ident = CustomPluginMetadata`. Defaults to the plugin name in
  UpperCamelCase followed by `PluginMetadata` (e.g. `my-plugin` becomes
  `MyPluginMetadata`). Required when `name` is not a string literal.
- `skip_metadata_struct`: a literal `true` or `false`, defaulting to `false`.
  Set to `true` to implement the metadata trait for your own type without
  generating a struct definition.

All entries are optional, and a trailing comma is allowed. Duplicate or unknown
keys are rejected.

See [`mu_protocol::plugin::PluginMetadata`] for the metadata interface and
[`crate::alloc::PluginAlloc`] for the plugin allocator.
