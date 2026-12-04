//! `MaskingOpInterface`

use super::*;

// As upstream's `mlir/Dialect/Vector/Interfaces/MaskingOpInterface.td` defines it.

/// The 'MaskingOpInterface' defines an vector operation that can apply masking
/// to its own or other vector operations.
///
pub trait MaskingOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the mask value of this masking operation.
    fn get_mask(&self, cx: &C::Ir<'a>, op: OpId) -> Option<ValueId>;

    /// Returns the operation masked by this masking operation.
    fn get_maskable_op(&self, cx: &C::Ir<'a>, op: OpId) -> Option<OpId>;

    /// Returns true if the masking operation has a passthru value.
    fn has_passthru(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Returns the passthru value of this masking operation.
    fn get_passthru(&self, cx: &C::Ir<'a>, op: OpId) -> ValueId;
}

impl<C: Context> Interface for dyn MaskingOpInterface<'static, C> {
    type Dyn<'a> = dyn MaskingOpInterface<'a, C> + 'a;
}
