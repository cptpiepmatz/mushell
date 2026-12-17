use proc_macro::TokenStream;

mod plugin;

/// See [`PluginFields`](mu_plugin::PluginFields) for usage and the field reference.
#[allow(rustdoc::broken_intra_doc_links)]
#[proc_macro]
pub fn plugin(input: TokenStream) -> TokenStream {
    plugin::plugin(input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
