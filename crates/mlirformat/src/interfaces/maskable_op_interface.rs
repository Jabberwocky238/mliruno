//! `MaskableOpInterface`

use super::*;

// As upstream's `mlir/Dialect/Vector/Interfaces/MaskableOpInterface.td` defines it.

/// The 'MaskableOpInterface' defines an operation that can be masked using a
/// MaskingOpInterface (e.g., `vector.mask`) and provides information about its
/// masking constraints and semantics.
///
pub trait MaskableOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns true if the operation is masked by a MaskingOpInterface.
    fn is_masked(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Returns the MaskingOpInterface masking this operation.
    fn get_masking_op(&self, cx: &C::Ir<'a>, op: OpId) -> Option<OpId>;

    /// Returns true if the operation can have a passthru argument when masked.
    fn supports_passthru(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Returns the mask type expected by this operation. Mostly used for verification purposes. It requires the operation to be vectorized.
    fn get_expected_mask_type(&self, cx: &C::Ir<'a>, op: OpId) -> Type<'a>;
}

impl<C: Context> Interface for dyn MaskableOpInterface<'static, C> {
    type Dyn<'a> = dyn MaskableOpInterface<'a, C> + 'a;
}
