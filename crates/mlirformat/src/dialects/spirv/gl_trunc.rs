#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Trunc`: Rounds to the nearest whole number toward zero
///
/// Result is the value equal to the nearest whole number to x whose absolute
/// value is not larger than the absolute value of x.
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
/// %2 = spirv.GL.Trunc %0 : f32
/// %3 = spirv.GL.Trunc %1 : vector<3xf16>
/// ```
#[mlir::op("spirv.GL.Trunc", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLTruncOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}
