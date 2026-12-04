#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.CL.fma`: Compute the correctly rounded floating-point representation of the sum     of c with the infinitely precise product of a and b. Rounding of     intermediate products shall not occur. Edge case results are per the     IEEE 754-2008 standard.
///
/// Result Type, a, b and c must be floating-point or vector(2,3,4,8,16) of
/// floating-point values.
///
/// All of the operands, including the Result Type operand, must be of the
/// same type.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.CL.fma %a, %b, %c : f32
/// %1 = spirv.CL.fma %a, %b, %c : vector<3xf16>
/// ```
#[mlir::op("spirv.CL.fma", format = "$x `,` $y `,` $z attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct CLFmaOp<'a> {
    #[slot(result)]
    pub x: ValueId,
    #[slot(result)]
    pub y: ValueId,
    #[slot(result)]
    pub z: ValueId,
    pub result: Type<'a>,
}
