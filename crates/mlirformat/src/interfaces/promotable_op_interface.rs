//! `PromotableOpInterface`

use super::*;

/// Describes an operation that can be transformed or deleted so it no longer
/// uses a provided value (blocking use), in case this would allow the promotion
/// of a memory slot.
///
pub trait PromotableOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Checks that this operation can be promoted to no longer use the provided
    /// blocking uses, in order to allow optimization.
    ///
    /// If the removal procedure of the use will require that other uses get
    /// removed, that dependency should be added to the `newBlockingUses`
    /// argument. Dependent uses must only be uses of results of this operation.
    ///
    /// No IR mutation is allowed in this method.
    ///
    fn can_uses_be_removed(&self, cx: &C::Ir<'a>, op: OpId, blocking_uses: &[Operand], datalayout: &C::DataLayout) -> (bool, Vec<Operand>);

    /// Transforms IR to ensure that the current operation does not use the
    /// provided blocking uses anymore. In contrast to
    /// `PromotableMemOpInterface`, operations implementing this interface
    /// must not need access to the reaching definition of the content of the
    /// slot.
    ///
    /// During the transformation, *no operation should be deleted*.
    /// The operation can only schedule its own deletion by returning the
    /// appropriate `DeletionKind`. The deletion must be legal assuming the
    /// blocking uses passed through the `newBlockingUses` list in
    /// `canUseBeRemoved` have been removed.
    ///
    /// After calling this method, the blocking uses should have disappeared
    /// or this operation should have scheduled its own deletion.
    ///
    /// This method will only be called after ensuring promotion is allowed via
    /// `canUseBeRemoved`. The requested blocking use removal may or may not
    /// have been done at the point of calling this method, but it will be done
    /// eventually.
    ///
    /// The builder is located after the promotable operation on call.
    ///
    fn remove_blocking_uses(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, blocking_uses: &[Operand]) -> Deletion;

    /// Indicates whether the promoted operation needs to visit the SSA values
    /// that replace the memory slot.
    ///
    /// If true, `visitReplacedValues` will be called once for this operation
    /// after all reaching definitions have been computed but before any
    /// blocking uses are removed.
    ///
    /// This should only return true if the intended transformation applies
    /// to all replaced values. Replaced values must not be deleted.
    ///
    fn requires_replaced_values(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Transforms the IR using the SSA values replacing the memory slot.
    ///
    /// Called after all reaching definitions for the slot have been computed
    /// but before any blocking uses are removed, provided
    /// `requiresReplacedValues` returns true. `mutatedDefs` contains the
    /// replacing values. Any new uses of a load result created here will be
    /// automatically redirected to its reaching definition when the load is
    /// replaced.
    ///
    /// The builder is positioned after the promotable operation.
    /// No operations may be deleted during this transformation.
    ///
    fn visit_replaced_values(&self, rw: &mut C::Builder<'_, 'a>, op: OpId, mutated_defs: &[(OpId, ValueId)]);
}

impl<C: Context> Interface for dyn PromotableOpInterface<'static, C> {
    type Dyn<'a> = dyn PromotableOpInterface<'a, C> + 'a;
}
