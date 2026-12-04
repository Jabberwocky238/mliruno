#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.INTEL.ConvertBF16ToF`: See extension SPV_INTEL_bfloat16_conversion
///
/// Interpret a 16-bit integer as bfloat16 and convert the value numerically to 32-bit floating point type.
///
/// Result Type must be a scalar or vector of floating-point. The component width must be 32 bits.
///
/// Bfloat16 Value must be a scalar or vector of integer type, which is interpreted as a bfloat16 type.
/// The type must have the same number of components as the Result Type. The component width must be 16 bits.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.ConvertBF16ToF %0 : i16 to f32
/// %3 = spirv.ConvertBF16ToF %2 : vector<3xi16> to vector<3xf32>
/// ```
#[mlir::op("spirv.INTEL.ConvertBF16ToF", format = "$operand attr-dict `:` type($operand) `to` type($result)", results(result), traits(SameOperandsAndResultShape))]
pub struct INTELConvertBF16ToFOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}
