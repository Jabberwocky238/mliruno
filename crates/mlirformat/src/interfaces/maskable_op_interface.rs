//! `MaskableOpInterface`

use super::*;

// As upstream's `mlir/Dialect/Vector/Interfaces/MaskableOpInterface.td` defines it.

/// The 'MaskableOpInterface' defines an operation that can be masked using a
/// MaskingOpInterface (e.g., `vector.mask`) and provides information about its
/// masking constraints and semantics.
///
pub trait MaskableOpInterface<'a>: Op<'a> {
    /// Returns true if the operation is masked by a MaskingOpInterface.
    fn is_masked<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> bool;

    /// Returns the MaskingOpInterface masking this operation.
    fn get_masking_op<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<OpId>;

    /// Returns true if the operation can have a passthru argument when masked.
    fn supports_passthru<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> bool;

    /// Returns the mask type expected by this operation. Mostly used for verification purposes. It requires the operation to be vectorized.
    fn get_expected_mask_type<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Type<'a>;
}
