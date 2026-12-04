#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl.operands`: Define a range of input operands in a pattern
///
/// `pdl.operands` operations capture external operand range edges into an
/// operation node that originate from operations or block arguments not
/// otherwise specified within the pattern (i.e. via `pdl.result` or
/// `pdl.results`). These operations define groups of input operands into a
/// given operation. A `pdl.operands` may partially constrain a set of input
/// operands by specifying expected value types (via `pdl.types` operations).
///
/// Example:
///
/// ```mlir
/// // Define a range of input operands:
/// %operands = pdl.operands
///
/// // Define a range of input operands with expected types:
/// %types = pdl.types : [i32, i64, i32]
/// %typed_operands = pdl.operands : %types
/// ```
#[mlir::op("pdl.operands", format = "(`:` $valueType^)? attr-dict", results(value), traits(HasParent = [PatternOp]))]
pub struct OperandsOp<'a> {
    #[slot(value_type_ty, name = "valueType")]
    pub value_type: Vec<ValueId>,
    #[dtype(is = "!pdl.range<type>")]
    pub value_type_ty: Type<'a>,
    #[dtype(is = "!pdl.range<value>", strip = "pdl.range")]
    pub value: Type<'a>,
}
