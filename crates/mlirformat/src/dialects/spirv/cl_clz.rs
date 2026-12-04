#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.CL.clz`: Count leading zeros in operand
///
/// Returns the number of most-significant 0-bits in x.
///
/// Result Type and x must be integer or vector(2,3,4,8,16) of
/// integer values.
///
/// All of the operands, including the Result Type operand, must be of the
/// same type.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.CL.clz %0 : i32
/// %3 = spirv.CL.clz %1 : vector<3xi16>
/// ```
#[mlir::op("spirv.CL.clz", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct CLClzOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}
