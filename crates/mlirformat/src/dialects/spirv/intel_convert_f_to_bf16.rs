#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.INTEL.ConvertFToBF16`: See extension SPV_INTEL_bfloat16_conversion
///
/// Convert value numerically from 32-bit floating point to bfloat16,
/// which is represented as a 16-bit unsigned integer.
///
/// Result Type must be a scalar or vector of integer type.
/// The component width must be 16 bits. Bit pattern in the Result represents a bfloat16 value.
///
/// Float Value must be a scalar or vector of floating-point type.
/// It must have the same number of components as Result Type. The component width must be 32 bits.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.ConvertFToBF16 %0 : f32 to i16
/// %3 = spirv.ConvertFToBF16 %2 : vector<3xf32> to vector<3xi16>
/// ```
#[mlir::op("spirv.INTEL.ConvertFToBF16", format = "$operand attr-dict `:` type($operand) `to` type($result)", results(result), traits(SameOperandsAndResultShape))]
pub struct INTELConvertFToBF16Op<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}
