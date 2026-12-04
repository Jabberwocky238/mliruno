//! `MemoryEffectOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/SideEffectInterfaces.td` defines it.

/// An interface used to query information about the memory effects applied by
/// an operation.
///
pub trait MemoryEffectOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Collects all of the operation's effects into `effects`.
    ///
    fn get_effects(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<EffectInstance>;
}

impl<C: Context> Interface for dyn MemoryEffectOpInterface<'static, C> {
    type Dyn<'a> = dyn MemoryEffectOpInterface<'a, C> + 'a;
}
