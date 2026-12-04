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
pub trait TransformOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Applies the transformation represented by the current operation. This
    /// accepts as arguments the object that must be populated with results of
    /// the current transformation and a transformation state object that can be
    /// used for queries, e.g., to obtain the list of operations on which the
    /// transformation represented by the current op is targeted. Returns a
    /// special status object indicating whether the transformation succeeded
    /// or failed, and, if it failed, whether the failure is recoverable or not.
    ///
    /// IR must be created, modified and deleted with the provided rewriter.
    /// implementations are responsible for setting the insertion point of the
    /// rewriter to the desired location.
    ///
    fn apply(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, transform_results: &mut TransformResults<'a>, state: &mut TransformState<'a>) -> Diagnosed;

    /// Indicates whether the op instance allows its handle operands to be
    /// associated with the same payload operations.
    ///
    fn allows_repeated_handle_operands(&self, cx: &C::Ir<'a>, op: OpId) -> bool;
}

impl<C: Context> Interface for dyn TransformOpInterface<'static, C> {
    type Dyn<'a> = dyn TransformOpInterface<'a, C> + 'a;
}
