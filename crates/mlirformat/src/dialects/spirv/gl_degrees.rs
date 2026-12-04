#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GL.Degrees`: Convert a quantity in radians to degrees
///
/// Result is the quantity in degrees for the quantity x given in radians, i.e.,
/// (180 / π) * x.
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
/// %2 = spirv.GL.Degrees %0 : f32
/// %3 = spirv.GL.Degrees %1 : vector<3xf16>
/// ```
#[mlir::op("spirv.GL.Degrees", format = "$operand `:` type($operand) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType), effects())]
pub struct GLDegreesOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}
