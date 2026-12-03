//! Extending mlirformat from outside, as MLIR's dialect plugins do: a [`Plugin`] adds what it
//! brings (dialects: their ops, formats, op infos, type and attribute parameters) to an
//! [`MlirOpt`]. Each crate above has a `Plugin` of its own whose registry also hands out this
//! one's, so a plugin of a higher crate can bring dialects too.

use crate::MlirOpt;

/// What an outside crate adds to mlirformat.
pub trait Plugin: Send + Sync {
    /// The plugin's name, for diagnostics ("sample").
    fn name(&self) -> &str;

    /// Adds the plugin's dialects (`MlirOpt::load`) to `opt`.
    fn register(&self, opt: &mut MlirOpt);
}

impl MlirOpt {
    /// Adds `plugin`'s dialects.
    pub fn plugin(&mut self, plugin: &dyn Plugin) -> &mut Self {
        plugin.register(self);
        self
    }
}
