//! Extending mlirpass from outside, as MLIR's pass and dialect plugins do: a [`Plugin`] adds
//! passes ([`Passes`]), op interfaces of its dialects ([`Interfaces`]: folds, effects,
//! canonicalization patterns, bufferization) and, through [`Registry::format`], the dialects
//! themselves. The interfaces' extension slots (`Interfaces::extension_mut`) carry the
//! registries of the crates above, so their plugins reach a pass through its body's `Ctx`.

use mlirformat::MlirOpt;

use crate::{Interfaces, OpInterfaces, Passes};

/// What a plugin of this crate adds to. `'i` is how long the op interfaces it registers live: as
/// long as the plugin itself, or `'static`.
pub struct Registry<'r, 'i> {
    /// mlirformat's registry: the dialects (`mlirformat::Plugin`).
    pub format: &'r mut MlirOpt,
    /// The passes a pipeline names.
    pub passes: &'r mut Passes,
    /// Each dialect's op interfaces, and the extension slots of the crates above.
    pub interfaces: &'r mut Interfaces<'i>,
}

impl<'i> Registry<'_, 'i> {
    /// Adds `plugin`'s passes, interfaces and dialects.
    pub fn plugin(&mut self, plugin: &'i dyn Plugin) -> &mut Self {
        plugin.register(self);
        self
    }

    /// Registers a dialect's op interfaces.
    pub fn interfaces(&mut self, d: &'i dyn OpInterfaces) -> &mut Self {
        self.interfaces.register(d);
        self
    }
}

/// What an outside crate adds to mlirpass.
pub trait Plugin: Send + Sync {
    /// The plugin's name, for diagnostics.
    fn name(&self) -> &str;

    /// Adds the plugin's passes (`Passes::register`), op interfaces and dialects.
    fn register<'i>(&'i self, r: &mut Registry<'_, 'i>);
}
