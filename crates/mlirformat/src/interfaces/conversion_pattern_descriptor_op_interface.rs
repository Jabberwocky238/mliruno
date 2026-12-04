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
pub trait ConversionPatternDescriptorOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Populate conversion patterns into the given pattern set with the
    /// given type converter.
    ///
    fn populate_patterns(&self, cx: &C::Ir<'a>, op: OpId, type_converter: &mut C::TypeConverter<'a>, patterns: &mut C::ConversionPatterns<'a>);

    /// Populate the ConversionTarget using the final TypeConverter. The default
    /// implementation is to do nothing. Overriding this method can be useful
    /// in order to setup the ConversionTarget for structural type conversions.
    /// In such a situation, an op's legality depends on using the TypeConverter
    /// to determine whether the op's operand and result types are legal
    /// (defined as converting to themselves).
    ///
    ///
    fn populate_conversion_target_rules(&self, cx: &C::Ir<'a>, op: OpId, type_converter: &C::TypeConverter<'a>, conversion_target: &mut C::ConversionTarget<'a>);

    /// Return the type converter to be used with this pattern set. If no
    /// type converter is specified, the default type converter of the enclosing
    /// "apply_conversion_patterns" op is used.
    ///
    fn get_type_converter(&self, cx: &C::Ir<'a>, op: OpId) -> Option<Box<C::TypeConverter<'a>>>;

    /// Verify the default type converter that is provided by the enclosing
    /// "apply_conversion_patterns" op.
    ///
    fn verify_type_converter(&self, cx: &C::Ir<'a>, op: OpId, builder: OpId) -> Result<(), Error>;
}

impl<C: Context> Interface for dyn ConversionPatternDescriptorOpInterface<'static, C> {
    type Dyn<'a> = dyn ConversionPatternDescriptorOpInterface<'a, C> + 'a;
}
