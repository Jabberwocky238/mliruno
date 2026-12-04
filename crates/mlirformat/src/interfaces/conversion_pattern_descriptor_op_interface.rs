//! `ConversionPatternDescriptorOpInterface`

use super::*;

/// This interface should be implemented by ops that select conversion patterns
/// of a `transform.apply_patterns` op. It provides a method to populate a
/// rewrite pattern set with conversion patterns.
///
/// Note: Non-conversion rewrite patterns should not be populated with
/// `ConversionPatternDescriptorOpInterface` because it is not generally safe
/// to use non-conversion rewrite patterns as part of a dialect conversion.
///
pub trait ConversionPatternDescriptorOpInterface<'a>: Op<'a> {
    /// Verify the default type converter that is provided by the enclosing
    /// "apply_conversion_patterns" op.
    ///
    fn verify_type_converter<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, builder: OpId) -> Result<(), Error>;
}
