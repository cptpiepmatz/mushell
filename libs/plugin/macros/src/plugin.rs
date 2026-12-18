use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Expr, Ident, Token, Type};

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
            unknown => {
                let suggestion = ["plugin", "create", "name", "description", "version"]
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

pub fn plugin(input: proc_macro2::TokenStream) -> syn::Result<proc_macro2::TokenStream> {
    let metadata: PluginMetadata = syn::parse2(input)?;
    let keys = ["plugin", "create", "name", "description", "version"].map(|name| {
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
        pub unsafe extern "C" fn init(runtime: ::mu_abi::Runtime) {
            unsafe { ::mu_plugin::init(runtime) }
        }

        const _: ::mu_abi::Init = init;

        /// Creates and transfers a fresh plugin instance and its metadata to the host.
        ///
        /// # Safety
        ///
        /// Runtime initialization must have succeeded. The caller must destroy
        /// the returned instance through its vtable before unloading this library.
        #[unsafe(export_name = "mu_plugin_create")]
        pub unsafe extern "C" fn plugin_create() -> ::mu_abi::plugin::PluginExport {
            let plugin: #plugin = #construct_plugin;
            let metadata = PluginMetadata::new(plugin);
            ::mu_protocol::plugin::into_abi_plugin_export(metadata)
        }

        const _: ::mu_abi::plugin::CreatePlugin = plugin_create;

        #[cfg(not(test))]
        #[global_allocator]
        static ALLOCATOR: ::mu_plugin::alloc::PluginAlloc = ::mu_plugin::alloc::PluginAlloc;

        pub struct PluginMetadata {
            pub plugin: #plugin,
        }

        impl PluginMetadata {
            pub fn new(plugin: #plugin) -> Self {
                Self { plugin }
            }
        }

        impl ::mu_protocol::plugin::PluginMetadata for PluginMetadata {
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

        impl ::mu_protocol::plugin::PluginMetadataExport for PluginMetadata {
            type Plugin = #plugin;

            fn into_plugin(self) -> Self::Plugin {
                self.plugin
            }
        }

    })
}
