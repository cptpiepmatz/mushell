use heck::ToUpperCamelCase;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Expr, Ident, Lit, LitBool, Token, Type};

struct PluginMetadataEntry {
    key: Ident,
    value: PluginMetadataValue,
}

enum PluginMetadataValue {
    Plugin(Type),
    Create(Expr),
    Name(Expr),
    Description(Expr),
    Version(Expr),
    MetadataIdent(Ident),
    SkipMetadataStruct(LitBool),
}

impl Parse for PluginMetadataEntry {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let key: Ident = input.parse()?;
        input.parse::<Token![=]>()?;
        let value = match key.to_string().as_str() {
            "plugin" => PluginMetadataValue::Plugin(input.parse()?),
            "create" => PluginMetadataValue::Create(input.parse()?),
            "name" => PluginMetadataValue::Name(input.parse()?),
            "description" => PluginMetadataValue::Description(input.parse()?),
            "version" => PluginMetadataValue::Version(input.parse()?),
            "metadata_ident" => PluginMetadataValue::MetadataIdent(input.parse()?),
            "skip_metadata_struct" => PluginMetadataValue::SkipMetadataStruct(input.parse()?),
            unknown => {
                let suggestion = [
                    "plugin",
                    "create",
                    "name",
                    "description",
                    "version",
                    "metadata_ident",
                    "skip_metadata_struct",
                ]
                .into_iter()
                .map(|name| (name, strsim::damerau_levenshtein(unknown, name)))
                .min_by_key(|(_, distance)| *distance)
                .filter(|(_, distance)| *distance <= 2);
                let mut message = format!("unknown plugin metadata field `{unknown}`");
                if let Some((name, _)) = suggestion {
                    message.push_str(&format!("; did you mean `{name}`?"));
                }
                return Err(syn::Error::new(key.span(), message));
            }
        };
        Ok(Self { key, value })
    }
}

#[derive(Default)]
pub struct PluginMetadata {
    keys: Vec<Ident>,
    plugin: Option<Type>,
    create: Option<Expr>,
    name: Option<Expr>,
    description: Option<Expr>,
    version: Option<Expr>,
    metadata_ident: Option<Ident>,
    skip_metadata_struct: Option<LitBool>,
}

impl Parse for PluginMetadata {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let entries = Punctuated::<PluginMetadataEntry, Token![,]>::parse_terminated(input)?;
        let mut metadata = Self::default();

        for PluginMetadataEntry { key, value } in entries {
            let duplicate = match value {
                PluginMetadataValue::Plugin(value) => metadata.plugin.replace(value).is_some(),
                PluginMetadataValue::Create(value) => metadata.create.replace(value).is_some(),
                PluginMetadataValue::Name(value) => metadata.name.replace(value).is_some(),
                PluginMetadataValue::Description(value) => {
                    metadata.description.replace(value).is_some()
                }
                PluginMetadataValue::Version(value) => metadata.version.replace(value).is_some(),
                PluginMetadataValue::MetadataIdent(value) => {
                    metadata.metadata_ident.replace(value).is_some()
                }
                PluginMetadataValue::SkipMetadataStruct(value) => {
                    metadata.skip_metadata_struct.replace(value).is_some()
                }
            };

            if duplicate {
                return Err(syn::Error::new(
                    key.span(),
                    format!("duplicate plugin metadata field `{key}`"),
                ));
            }
            metadata.keys.push(key);
        }

        Ok(metadata)
    }
}

fn plugin_name(name: Option<Expr>) -> syn::Result<Expr> {
    if let Some(name) = name {
        return Ok(name);
    }

    let name = std::env::var("CARGO_PKG_NAME").map_err(|error| {
        syn::Error::new(
            proc_macro2::Span::call_site(),
            format!(
                "cannot determine plugin name from CARGO_PKG_NAME: {error}; specify `name = ...`"
            ),
        )
    })?;

    Ok(syn::parse_quote!(#name))
}

fn plugin_metadata_ident(name: &Expr, metadata_ident: Option<Ident>) -> syn::Result<Ident> {
    if let Some(metadata_ident) = metadata_ident {
        return Ok(metadata_ident);
    }

    if let Expr::Lit(literal) = name
        && let Lit::Str(name) = &literal.lit
    {
        let generated = format!("{}PluginMetadata", name.value().to_upper_camel_case());
        let mut ident = syn::parse_str::<Ident>(&generated).map_err(|_| {
            syn::Error::new_spanned(
                name,
                "plugin name does not produce a valid identifier; specify `metadata_ident = ...`",
            )
        })?;
        ident.set_span(name.span());
        return Ok(ident);
    }

    Err(syn::Error::new_spanned(
        name,
        "cannot derive an identifier from a nonliteral plugin name; specify `metadata_ident = ...`",
    ))
}

pub fn plugin(input: proc_macro2::TokenStream) -> syn::Result<proc_macro2::TokenStream> {
    let metadata: PluginMetadata = syn::parse2(input)?;
    let keys = [
        "plugin",
        "create",
        "name",
        "description",
        "version",
        "metadata_ident",
        "skip_metadata_struct",
    ]
    .map(|name| {
        metadata
            .keys
            .iter()
            .find(|key| *key == name)
            .cloned()
            .unwrap_or_else(|| Ident::new(name, proc_macro2::Span::mixed_site()))
    });
    let plugin = metadata.plugin.ok_or_else(|| {
        syn::Error::new(
            proc_macro2::Span::call_site(),
            "missing plugin type; specify `plugin = ...`",
        )
    })?;
    let name = plugin_name(metadata.name)?;
    let metadata_ident = plugin_metadata_ident(&name, metadata.metadata_ident)?;
    let construct_plugin = if let Some(create) = metadata.create {
        quote::quote! { (#create)() }
    } else {
        let expression = syn::parse2::<Expr>(quote::quote!(#plugin)).map_err(|_| {
            syn::Error::new_spanned(
                &plugin,
                "plugin type cannot be used as a unit constructor; specify `create = ...`",
            )
        })?;
        quote::quote! { #expression }
    };
    let metadata_struct = if metadata.skip_metadata_struct.is_some_and(|skip| skip.value) {
        None
    } else {
        Some(quote::quote! {
            pub struct #metadata_ident {
                pub plugin: #plugin,
            }

            impl #metadata_ident {
                pub fn new(plugin: #plugin) -> Self {
                    Self { plugin }
                }
            }
        })
    };
    let description = metadata
        .description
        .unwrap_or_else(|| syn::parse_quote!(::core::env!("CARGO_PKG_DESCRIPTION")));
    let version = metadata.version.unwrap_or_else(|| {
        syn::parse_quote! {
            ::core::env!("CARGO_PKG_VERSION")
                .parse()
                .expect("cargo pkg version is valid semver")
        }
    });

    Ok(quote::quote! {
        const _: () = {
            let _ = ::mu_plugin::PluginFields {
                #(#keys: (),)*
            };
        };

        #[unsafe(export_name = "MU_ABI_VERSION")]
        pub static ABI_VERSION: ::mu_abi::version::CoreVersion = ::mu_abi::version::VERSION;

        #[unsafe(export_name = "mu_init")]
        pub unsafe extern "C" fn init(runtime: ::mu_abi::Runtime) -> bool {
            unsafe { ::mu_plugin::init(runtime) }
        }

        const _: ::mu_abi::Init = init;

        /// Creates metadata and transfers a fresh plugin instance to the host.
        ///
        /// # Safety
        ///
        /// Runtime initialization must have succeeded. The caller must destroy
        /// the returned instance through its vtable before unloading this library.
        #[unsafe(export_name = "mu_plugin_metadata")]
        pub unsafe extern "C" fn plugin_metadata() -> ::mu_abi::plugin::PluginMetadata {
            let plugin: #plugin = #construct_plugin;
            let metadata = #metadata_ident::new(plugin);
            ::mu_protocol::plugin::PluginMetadataExt::into_abi_plugin_metadata(metadata)
        }

        const _: ::mu_abi::plugin::GetMetadata = plugin_metadata;

        #[cfg(not(test))]
        #[global_allocator]
        static ALLOCATOR: ::mu_plugin::alloc::PluginAlloc = ::mu_plugin::alloc::PluginAlloc;

        #metadata_struct

        impl ::mu_protocol::plugin::PluginMetadata for #metadata_ident {
            type Plugin = #plugin;

            fn name(&self) -> &str {
                #name
            }

            fn description(&self) -> &str {
                #description
            }

            fn version(&self) -> ::mu_protocol::Version {
                #version
            }
        }

        impl ::mu_protocol::plugin::PluginMetadataExport for #metadata_ident {
            fn into_plugin(self) -> Self::Plugin {
                self.plugin
            }
        }

    })
}
