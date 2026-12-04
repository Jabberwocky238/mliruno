#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.SConvert`: Convert signed width.  This is either a truncate or a sign extend.
///
/// Result Type must be a scalar or vector of integer type.
///
/// Signed Value must be a scalar or vector of integer type.  It must have
/// the same number of components as Result Type.  The component width
/// cannot equal the component width in Result Type.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.SConvert %0 : i32 to i64
/// %3 = spirv.SConvert %2 : vector<3xi32> to vector<3xi64>
/// ```
#[mlir::op("spirv.SConvert", format = "$operand attr-dict `:` type($operand) `to` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultShape, SignedOp, UsableInSpecConstantOp), effects())]
pub struct SConvertOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}
