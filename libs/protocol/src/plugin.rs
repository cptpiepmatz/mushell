pub trait Plugin {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn version(&self) -> semver::Version;
}

pub trait PluginExt: Plugin {
    fn as_abi_plugin() -> mu_abi::plugin::Plugin;
}

impl<P: Plugin + ?Sized> PluginExt for P {
    fn as_abi_plugin() -> mu_abi::plugin::Plugin {
        todo!()
    }
}
