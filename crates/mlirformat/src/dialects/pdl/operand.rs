#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl.operand`: Define an external input operand in a pattern
///
/// `pdl.operand` operations capture external operand edges into an operation
/// node that originate from operations or block arguments not otherwise
/// specified within the pattern (i.e. via `pdl.result` or `pdl.results`). These
/// operations define individual operands of a given operation. A `pdl.operand`
/// may partially constrain an operand by specifying an expected value type
/// (via a `pdl.type` operation).
///
/// Example:
///
/// ```mlir
/// // Define an external operand:
/// %operand = pdl.operand
///
/// // Define an external operand with an expected type:
/// %type = pdl.type : i32
/// %operand = pdl.operand : %type
/// ```
#[mlir::op("pdl.operand", format = "(`:` $valueType^)? attr-dict", results(value), traits(HasParent = [PatternOp]))]
pub struct OperandOp<'a> {
    #[slot(value_type_ty, name = "valueType")]
    pub value_type: Vec<ValueId>,
    #[dtype(is = "!pdl.type")]
    pub value_type_ty: Type<'a>,
    #[dtype(is = "!pdl.value")]
    pub value: Type<'a>,
}
