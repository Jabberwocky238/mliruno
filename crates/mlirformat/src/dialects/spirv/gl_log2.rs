#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Log2`: Result is the base-2 logarithm of x
///
/// Result is the base-2 logarithm of x, i.e., the value y which satisfies the
/// equation x = 2**y. The resulting value is NaN if x < 0. Moreover:
///
/// ```text
/// log(Inf) = Inf
/// log(1.0) = +0
/// log(±0) = -Inf
/// ```
///
/// The operand x must be a scalar or vector whose component type is 16-bit or
/// 32-bit floating-point.
///
/// Result Type and the type of x must be the same type. Results are computed
/// per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.Log2 %0 : f32
/// %3 = spirv.GL.Log2 %1 : vector<3xf16>
/// ```
#[mlir::op("spirv.GL.Log2", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLLog2Op<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}
