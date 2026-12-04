//! `MemoryEffectOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/SideEffectInterfaces.td` defines it.

/// An interface used to query information about the memory effects applied by
/// an operation.
///
pub trait MemoryEffectOpInterface<'a>: Op<'a> {
    /// Collects all of the operation's effects into `effects`.
    ///
    fn get_effects<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<EffectInstance>;
}
