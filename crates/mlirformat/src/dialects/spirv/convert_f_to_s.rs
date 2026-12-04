#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ConvertFToS`: Convert value numerically from floating point to signed integer, with     round toward 0.0.
///
/// Result Type must be a scalar or vector of integer type.
///
/// Float Value must be a scalar or vector of floating-point type.  It must
/// have the same number of components as Result Type.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.ConvertFToS %0 : f32 to i32
/// %3 = spirv.ConvertFToS %2 : vector<3xf32> to vector<3xi32>
/// ```
#[mlir::op("spirv.ConvertFToS", format = "$operand attr-dict `:` type($operand) `to` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultShape), effects())]
pub struct ConvertFToSOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}
