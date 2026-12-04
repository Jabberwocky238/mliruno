//! `AlignmentAttrOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/AlignmentAttrInterface.td` defines it.

/// An interface for operations that carry an optional alignment attribute and
/// want to expose it as an `llvm::MaybeAlign` helper.
///
pub trait AlignmentAttrOpInterface<'a>: Op<'a> {
    /// Returns the alignment encoded on the operation as an `llvm::MaybeAlign`.
    /// Operations providing a differently named accessor can override the
    /// default implementation.
    ///
    fn get_maybe_align<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<u64>;
}
