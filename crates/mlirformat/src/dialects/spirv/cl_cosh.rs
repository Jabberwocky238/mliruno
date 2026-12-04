#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.CL.cosh`: Compute the hyperbolic cosine of x radians.
///
/// Result Type and x must be floating-point or vector(2,3,4,8,16) of
/// floating-point values.
///
/// All of the operands, including the Result Type operand, must be of the
/// same type.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.CL.cosh %0 : f32
/// %3 = spirv.CL.cosh %1 : vector<4xf16>
/// ```
#[mlir::op("spirv.CL.cosh", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct CLCoshOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}
