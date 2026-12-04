//! `TypeConverterBuilderOpInterface`

use super::*;

/// This interface should be implemented by ops that specify a type converter
/// for a dialect conversion, or to populate a type converter with
/// conversions.
///
/// When such ops are intended to be used with "apply_conversion_patterns" or
/// other operations that expect a type converter, a non-default implementation
/// of `getTypeConverter` should be implemented. For use with "cast_and_call"
/// like ops that construct a type converter iteratively, non-default
/// `populateTypeMaterializations` should be implemented.
///
pub trait TypeConverterBuilderOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Return the type converter to be used with a dialect conversion.
    ///
    fn get_type_converter(&self, cx: &C::Ir<'a>, op: OpId) -> Option<Box<C::TypeConverter<'a>>>;

    /// Return the type of type converter that this `getTypeConverter` returns.
    /// This function is used for op verification.
    ///
    fn get_type_converter_type(&self, cx: &C::Ir<'a>, op: OpId) -> String;

    /// Populate the given type converter with source/target materialization
    /// functions.
    ///
    fn populate_type_materializations(&self, cx: &C::Ir<'a>, op: OpId, converter: &mut C::TypeConverter<'a>);
}

impl<C: Context> Interface for dyn TypeConverterBuilderOpInterface<'static, C> {
    type Dyn<'a> = dyn TypeConverterBuilderOpInterface<'a, C> + 'a;
}
