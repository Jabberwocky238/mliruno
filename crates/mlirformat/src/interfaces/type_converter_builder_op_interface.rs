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
pub trait TypeConverterBuilderOpInterface<'a>: Op<'a> {
    /// Return the type of type converter that this `getTypeConverter` returns.
    /// This function is used for op verification.
    ///
    fn get_type_converter_type<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> String;
}
