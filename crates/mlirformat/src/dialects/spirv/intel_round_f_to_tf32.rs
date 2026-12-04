#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.INTEL.RoundFToTF32`: See extension SPV_INTEL_tensor_float32_conversion
///
/// Convert value numerically from a 32-bit floating point type to tensor float32,
/// with rounding to the nearest even.
///
/// Result Type must be a scalar or vector of 32-bit floating-point type.
/// The component width must be 32 bits. Bit pattern in the Result represents a tensor float32 value.
///
/// Float Value must be a scalar or vector of floating-point type.
/// It must have the same number of components as Result Type. The component width must be 32 bits.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.RoundFToTF32 %0 : f32 to f32
/// %3 = spirv.RoundFToTF32 %2 : vector<3xf32> to vector<3xf32>
/// ```
#[mlir::op("spirv.INTEL.RoundFToTF32", format = "$operand attr-dict `:` type($operand) `to` type($result)", results(result), traits(SameOperandsAndResultShape))]
pub struct INTELRoundFToTF32Op<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}
