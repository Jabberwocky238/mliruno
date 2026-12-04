#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.CL.mix`: Returns the linear blend of x & y implemented as: x + (y - x) * a
///
/// Result Type, x, y and a must be floating-point or vector(2,3,4,8,16) of
/// floating-point values.
///
/// All of the operands, including the Result Type operand, must be of the
/// same type.
///
/// Note: This instruction can be implemented using contractions such as mad
/// or fma.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.CL.mix %a, %b, %c : f32
/// %1 = spirv.CL.mix %a, %b, %c : vector<3xf16>
/// ```
#[mlir::op("spirv.CL.mix", format = "$x `,` $y `,` $z attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct CLMixOp<'a> {
    #[slot(result)]
    pub x: ValueId,
    #[slot(result)]
    pub y: ValueId,
    #[slot(result)]
    pub z: ValueId,
    pub result: Type<'a>,
}
