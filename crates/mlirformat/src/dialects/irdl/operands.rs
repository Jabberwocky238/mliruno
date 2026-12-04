#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `irdl.operands`: Define the operands of an operation
///
/// `irdl.operands` define the operands of the `irdl.operation` parent operation
/// definition. Each operand is named after an identifier.
///
/// In the following example, `irdl.operands` defines the operands of the
/// `mul` operation:
///
/// ```mlir
/// irdl.dialect @cmath {
///
///   irdl.type @complex { /* ... */ }
///
///   irdl.operation @mul {
///     %0 = irdl.any
///     %1 = irdl.parametric @cmath::@complex<%0>
///     irdl.results(res: %1)
///     irdl.operands(lhs: %1, rhs: %1)
///   }
/// }
/// ```
///
/// The `mul` operation will expect two operands of type `cmath.complex`, that
/// have the same type, and return a result of the same type.
///
/// The operands can also be marked as variadic or optional:
/// ```mlir
/// irdl.operands(foo: %0, bar: single %1, baz: optional %2, qux: variadic %3)
/// ```
///
/// Here, foo and bar are required single operands, baz is an optional operand,
/// and qux is a variadic operand.
///
/// When more than one operand is marked as optional or variadic, the operation
/// will expect a 'operandSegmentSizes' attribute that defines the number of
/// operands in each segment.
#[mlir::op("irdl.operands", format = "`` custom<NamedValueListWithVariadicity>($args, $names, $variadicity) attr-dict", traits(HasParent = [OperationOp]))]
pub struct OperandsOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub names: Attribute<'a>,
    #[attr(dialect = "irdl.variadicity_array")]
    pub variadicity: Attribute<'a>,
    #[dtype(is = "!irdl.attribute")]
    pub args_ty: Type<'a>,
}
