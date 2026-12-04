//! `SubsetExtractionOpInterface`

use super::*;

/// This interface can be implemented by ops that extract a value from
/// a source tensor at a specified subset. The elements in the source tensor
/// that are read by this extraction are called "subset".
///
/// Extraction ops must have a single result value.
///
pub trait SubsetExtractionOpInterface<'a, C: Context>: OpInterface<'a> + SubsetOpInterface<'a, C> {
    /// Return the source tensor operand.
    ///
    fn get_source_operand(&self, cx: &C::Ir<'a>, op: OpId) -> Operand;
}

impl<C: Context> Interface for dyn SubsetExtractionOpInterface<'static, C> {
    type Dyn<'a> = dyn SubsetExtractionOpInterface<'a, C> + 'a;
}
