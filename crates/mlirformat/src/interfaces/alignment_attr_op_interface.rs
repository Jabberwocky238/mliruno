//! `AlignmentAttrOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/AlignmentAttrInterface.td` defines it.

/// An interface for operations that carry an optional alignment attribute and
/// want to expose it as an `llvm::MaybeAlign` helper.
///
pub trait AlignmentAttrOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the alignment encoded on the operation as an `llvm::MaybeAlign`.
    /// Operations providing a differently named accessor can override the
    /// default implementation.
    ///
    fn get_maybe_align(&self, cx: &C::Ir<'a>, op: OpId) -> Option<u64>;
}

impl<C: Context> Interface for dyn AlignmentAttrOpInterface<'static, C> {
    type Dyn<'a> = dyn AlignmentAttrOpInterface<'a, C> + 'a;
}
