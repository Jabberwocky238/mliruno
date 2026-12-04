//! `TransformOpInterface`

use super::*;

// As upstream's `mlir/Dialect/Transform/Interfaces/TransformInterfaces.td` defines it.

/// This interface is to be implemented by operations that identify
/// transformations to be performed on other operations. The former are referred
/// to as transform IR operations. The latter are referred to as payload IR
/// operations. Such transform IR operations provide a fine-grain control
/// mechanism over how transformations are applied by using and defining
/// transform IR values, referred to as handles, that correspond to sets of
/// operations in the payload IR. Transformations are applied starting from the
/// operations identified by handles, but may affect other operations as well.
/// Further restrictions may be imposed by flows that rely on transform IR
/// operations to control transformations.
///
pub trait TransformOpInterface<'a>: Op<'a> {
    /// Indicates whether the op instance allows its handle operands to be
    /// associated with the same payload operations.
    ///
    fn allows_repeated_handle_operands<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> bool;
}
