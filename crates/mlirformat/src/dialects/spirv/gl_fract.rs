#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Fract`: Returns the `x - floor(x)` of the operand
///
/// Result is:
///
/// ```text
/// fract(x) = x - floor(x)
/// fract(±0) = +0
/// fract(±Inf) = NaN
/// ```
///
/// The operand x must be a scalar or vector whose component type is floating-point.
///
/// Result Type and the type of x must be the same type. Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %result = spirv.GL.Sqrt %x : f32
/// %result = spirv.GL.Sqrt %x : vector<3xf16>
/// ```
#[mlir::op("spirv.GL.Fract", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLFractOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}
