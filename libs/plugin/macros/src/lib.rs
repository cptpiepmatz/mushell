use proc_macro::TokenStream;

mod plugin;

#[doc = include_str!("plugin.rs.md")]
#[allow(rustdoc::broken_intra_doc_links)]
#[proc_macro]
pub fn plugin(input: TokenStream) -> TokenStream {
    plugin::plugin(input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
