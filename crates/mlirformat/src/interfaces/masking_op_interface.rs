//! `MaskingOpInterface`

use super::*;

// As upstream's `mlir/Dialect/Vector/Interfaces/MaskingOpInterface.td` defines it.

/// The 'MaskingOpInterface' defines an vector operation that can apply masking
/// to its own or other vector operations.
///
pub trait MaskingOpInterface<'a>: Op<'a> {
    /// Returns the mask value of this masking operation.
    fn get_mask<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<ValueId>;

    /// Returns the operation masked by this masking operation.
    fn get_maskable_op<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<OpId>;

    /// Returns true if the masking operation has a passthru value.
    fn has_passthru<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> bool;

    /// Returns the passthru value of this masking operation.
    fn get_passthru<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> ValueId;
}
