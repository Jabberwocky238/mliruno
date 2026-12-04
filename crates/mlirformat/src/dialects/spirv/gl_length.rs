#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Length`: Return the length of a vector x
///
/// Result is the length of vector x, i.e., sqrt(x[0]**2 + x[1]**2 + ...).
///
/// The operand x must be a scalar or vector whose component type is floating-point.
///
/// Result Type must be a scalar of the same type as the component type of x.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.Length %0 : vector<3xf32> -> f32
/// %3 = spirv.GL.Length %1 : f32 -> f32
/// ```
#[mlir::op("spirv.GL.Length", format = "$operand attr-dict `:` type($operand) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct GLLengthOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}
