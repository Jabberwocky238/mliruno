#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ConvertUToF`: Convert value numerically from unsigned integer to floating point.
///
/// Result Type must be a scalar or vector of floating-point type.
///
/// Unsigned Value must be a scalar or vector of integer type.  It must have
/// the same number of components as Result Type.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.ConvertUToF %0 : i32 to f32
/// %3 = spirv.ConvertUToF %2 : vector<3xi32> to vector<3xf32>
/// ```
#[mlir::op("spirv.ConvertUToF", format = "$operand attr-dict `:` type($operand) `to` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultShape, UnsignedOp), effects())]
pub struct ConvertUToFOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}
