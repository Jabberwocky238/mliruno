#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.FConvert`: Convert value numerically from one floating-point width to another     width.
///
/// Result Type must be a scalar or vector of floating-point type.
///
/// Float Value must be a scalar or vector of floating-point type.  It must
/// have the same number of components as Result Type.  The component width
/// cannot equal the component width in Result Type.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.FConvert %0 : f32 to f64
/// %3 = spirv.FConvert %2 : vector<3xf32> to vector<3xf64>
/// ```
#[mlir::op("spirv.FConvert", format = "$operand attr-dict `:` type($operand) `to` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultShape, UsableInSpecConstantOp), effects())]
pub struct FConvertOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}
