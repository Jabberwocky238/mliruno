#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.InverseSqrt`: Reciprocal of sqrt(operand)
///
/// Result is the reciprocal of sqrt x. The resulting value is NaN if x < 0.
///
/// The operand x must be a scalar or vector whose component type is
/// floating-point.
///
/// Result Type and the type of x must be the same type. Results are computed
/// per component.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.GL.InverseSqrt %0 : f32
/// %3 = spirv.GL.InverseSqrt %1 : vector<3xf16>
/// ```
#[mlir::op("spirv.GL.InverseSqrt", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLInverseSqrtOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}
