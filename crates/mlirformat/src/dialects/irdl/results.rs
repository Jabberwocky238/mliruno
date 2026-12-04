#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `irdl.results`: Define the results of an operation
///
/// `irdl.results` define the results of the `irdl.operation` parent operation
/// definition. Each result is named after an identifier.
///
/// In the following example, `irdl.results` defines the results of the
/// `get_values` operation:
///
/// ```mlir
/// irdl.dialect @cmath {
///
///   irdl.type @complex { /* ... */ }
///
///   /// Returns the real and imaginary parts of a complex number.
///   irdl.operation @get_values {
///     %0 = irdl.any
///     %1 = irdl.parametric @cmath::@complex<%0>
///     irdl.results(re: %0, im: %0)
///     irdl.operands(complex: %1)
///   }
/// }
/// ```
///
/// The operation will expect one operand of the `cmath.complex` type, and two
/// results that have the underlying type of the `cmath.complex`.
///
/// The results can also be marked as variadic or optional:
/// ```mlir
/// irdl.results(foo: %0, bar: single %1, baz: optional %2, qux: variadic %3)
/// ```
///
/// Here, foo and bar are required single results, baz is an optional result,
/// and qux is a variadic result.
///
/// When more than one result is marked as optional or variadic, the operation
/// will expect a 'resultSegmentSizes' attribute that defines the number of
/// results in each segment.
#[mlir::op("irdl.results", format = "`` custom<NamedValueListWithVariadicity>($args, $names, $variadicity) attr-dict", traits(HasParent = [OperationOp]))]
pub struct ResultsOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub names: Attribute<'a>,
    #[attr(dialect = "irdl.variadicity_array")]
    pub variadicity: Attribute<'a>,
    #[dtype(is = "!irdl.attribute")]
    pub args_ty: Type<'a>,
}
