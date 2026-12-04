//! `SubsetExtractionOpInterface`

use super::*;

/// This interface can be implemented by ops that extract a value from
/// a source tensor at a specified subset. The elements in the source tensor
/// that are read by this extraction are called "subset".
///
/// Extraction ops must have a single result value.
///
pub trait SubsetExtractionOpInterface<'a>: Op<'a> + SubsetOpInterface<'a> {
    /// Return the source tensor operand.
    ///
    fn get_source_operand<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Operand;
}
