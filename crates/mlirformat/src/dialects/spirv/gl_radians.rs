#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Radians`: Convert a quantity in degrees to radians
///
/// Result is the quantity in radians for the quantity x given in degrees, i.e.,
/// (π / 180) * x.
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
/// %2 = spirv.GL.Radians %0 : f32
/// %3 = spirv.GL.Radians %1 : vector<3xf16>
/// ```
#[mlir::op("spirv.GL.Radians", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLRadiansOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}
