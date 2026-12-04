//! Extending the export from outside: a [`Plugin`] adds its formats (a GPU's machine code, an
//! image) to a [`Registry`]. Plugins are composed statically: a program depending on this crate
//! hands its plugins to the registry it builds; nothing is loaded at run time.

use crate::Writers;

/// What a plugin of this crate adds to: the formats written.
pub struct Registry<'r> {
    pub writers: &'r mut Writers,
}

impl Registry<'_> {
    /// Adds `plugin`'s formats.
    pub fn plugin(&mut self, plugin: &dyn Plugin) -> &mut Self {
        plugin.register(self);
        self
    }
}

/// What an outside crate adds to the export.
pub trait Plugin: Send + Sync {
    /// The plugin's name, for diagnostics.
    fn name(&self) -> &str;

    /// Adds the formats the plugin brings.
    fn register(&self, r: &mut Registry<'_>);
}
