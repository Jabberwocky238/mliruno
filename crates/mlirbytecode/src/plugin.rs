//! Extending mlirbytecode from outside: a [`Plugin`] adds formats to read and write
//! ([`Binaries`]), and through [`Registry::format`] the dialects their ops come from.

use mlirformat::MlirOpt;

use crate::Binaries;

/// What a plugin of this crate adds to: the formats, and mlirformat's dialects below them.
pub struct Registry<'r> {
    /// mlirformat's registry: the dialects (`mlirformat::Plugin`).
    pub format: &'r mut MlirOpt,
    /// The formats read and written.
    pub binaries: &'r mut Binaries,
}

impl Registry<'_> {
    /// Adds `plugin`'s formats (and whatever else it registers).
    pub fn plugin(&mut self, plugin: &dyn Plugin) -> &mut Self {
        plugin.register(self);
        self
    }
}

/// What an outside crate adds to mlirbytecode.
pub trait Plugin: Send + Sync {
    /// The plugin's name, for diagnostics.
    fn name(&self) -> &str;

    /// Adds the plugin's formats (`Binaries::reads` / `writes`) and dialects.
    fn register(&self, r: &mut Registry<'_>);
}
