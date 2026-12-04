#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.get_defining_op`: Get the defining operation of a `Value`
///
/// `pdl_interp.get_defining_op` operations try to get the defining operation
/// of a specific value or range of values. In the case of range, the defining
/// op of the first value is returned. If the value is not an operation result
/// or range of operand results, null is returned.
///
/// Example:
///
/// ```mlir
/// %op = pdl_interp.get_defining_op of %value : !pdl.value
/// ```
#[mlir::op("pdl_interp.get_defining_op", format = "`of` $value `:` type($value) attr-dict", results(input_op), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct GetDefiningOpOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    pub value_ty: Type<'a>,
    #[dtype(is = "!pdl.operation")]
    pub input_op: Type<'a>,
}
