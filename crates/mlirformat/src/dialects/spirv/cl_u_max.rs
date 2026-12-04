#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.CL.u_max`: Return maximum of two unsigned integer operands
///
/// Returns y if x < y, otherwise it returns x, where x and y are treated as unsigned integers.
///
/// Result Type,x and y must be integer or vector(2,3,4,8,16) of integer values.
///
/// All of the operands, including the Result Type operand, must be of the same type.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.CL.u_max %0, %1 : i32
/// %3 = spirv.CL.u_max %0, %1 : vector<3xi16>
/// ```
#[mlir::op("spirv.CL.u_max", format = "$lhs `,` $rhs attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct CLUMaxOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
