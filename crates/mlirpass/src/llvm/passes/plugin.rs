//! Extending mlirllvm from outside, as MLIR's `ConvertToLLVMPatternInterface` lets a dialect do:
//! a [`Plugin`] adds lowerings of its dialects into llvm ([`Registry::to_llvm`]: what
//! `convert-to-llvm` and the GPU lowerings run), and through [`Registry::pass`] its passes, op
//! interfaces and dialects.

use crate::ToLlvmInterfaces;

/// What a plugin of this crate adds to: mlirpass's registry, and the lowerings into llvm kept in
/// its interfaces' extension slot.
pub struct Registry<'r, 'i> {
    /// mlirpass's registry: passes, op interfaces, dialects.
    pub pass: mlirpass::Registry<'r, 'i>,
}

impl<'i> Registry<'_, 'i> {
    /// The lowerings into llvm by dialect: the built-in ones until a plugin adds its own
    /// (`ToLlvmInterfaces::register`, `register_target`).
    pub fn to_llvm(&mut self) -> &mut ToLlvmInterfaces {
        self.pass.interfaces.extension_mut::<ToLlvmInterfaces>()
    }

    /// Adds `plugin`'s lowerings, passes, interfaces and dialects.
    pub fn plugin(&mut self, plugin: &'i dyn Plugin) -> &mut Self {
        plugin.register(self);
        self
    }
}

/// What an outside crate adds to mlirllvm.
pub trait Plugin: Send + Sync {
    /// The plugin's name, for diagnostics.
    fn name(&self) -> &str;

    /// Adds the plugin's lowerings into llvm and what it adds to mlirpass.
    fn register<'i>(&'i self, r: &mut Registry<'_, 'i>);
}
