#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.rescale`: Tosa rescale operator.
///
/// RESCALE is defined using an integer multiply, add, and shift.
///
/// Rescale supports two precisions of multiplier: 16-bit and 32-bit. The 32-bit multiplier
/// version supports two rounding modes to enable simpler lowering of existing frameworks
/// that use two stage rounding. All arithmetic is designed so that it does not overflow a
/// 64-bit accumulator and that the result fits in 32 bits. In particular, a 48-bit value
/// cannot be scaled with the 32-bit multiplier because the accumulator would need to have
/// 80 bits.
///
/// The shift and value range are limited to allow a variety of implementations. The limit
/// of 62 on shift allows the shift to be decomposed as two right shifts of 31.
///
/// This operation is not pure. Undefined behaviour may occur if the calculated
/// result underflows or overflows.
///
/// Supported rescalings:
/// * This table is showing the supported conversions from the TOSA Specification.
/// * The MLIR dialect here can be used to represent other conversions.
///
/// | Mode                   | Input | Output | Unsigned input | Unsigned output |
/// |------------------------|-------|--------|----------------|-----------------|
/// | signed 16 to 16        | int16 | int16  |  false         |  false          |
/// | signed 16 to 32        | int16 | int32  |  false         |  false          |
/// | signed 16 to 8         | int16 | int8   |  false         |  false          |
/// | signed 32 to 16        | int32 | int16  |  false         |  false          |
/// | signed 32 to 32        | int32 | int32  |  false         |  false          |
/// | signed 32 to 8         | int32 | int8   |  false         |  false          |
/// | signed 8 to 16         | int8  | int16  |  false         |  false          |
/// | signed 8 to 32         | int8  | int32  |  false         |  false          |
/// | signed 8 to 8          | int8  | int8   |  false         |  false          |
/// | signed 48 to 16        | int48 | int16  |  false         |  false          |
/// | signed 48 to 32        | int48 | int32  |  false         |  false          |
/// | signed 48 to 8         | int48 | int8   |  false         |  false          |
/// | unsigned 8 to signed 8 | uint8 | int8   |  true          |  false          |
/// | signed 8 to unsigned 8 | int8  | uint8  |  false         |  true           |
///
/// Generic form only (custom C++ syntax).
#[mlir::op("tosa.rescale", results(output), traits(TosaOp, TosaResolvableShapeOperands), effects(), ods("scale32" = C::Bool, "rounding_mode" = C::DialectCases("tosa.rounding_mode", Pick::OneOf(&["SINGLE_ROUND", "INEXACT_ROUND", "DOUBLE_ROUND"])), "per_channel" = C::Bool, "input_unsigned" = C::Bool, "output_unsigned" = C::Bool), kinds(operands = [K::Tensor, K::Tensor, K::Tensor, K::Any, K::Any], results = [K::Tensor]))]
pub struct RescaleOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(multiplier_ty)]
    pub multiplier: ValueId,
    #[slot(shift_ty)]
    pub shift: ValueId,
    #[slot(input_zp_ty)]
    pub input_zp: ValueId,
    #[slot(output_zp_ty)]
    pub output_zp: ValueId,
    pub scale32: Attribute<'a>,
    #[attr(dialect = "tosa.rounding_mode")]
    pub rounding_mode: Attribute<'a>,
    pub per_channel: Attribute<'a>,
    pub input_unsigned: Attribute<'a>,
    pub output_unsigned: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub multiplier_ty: Type<'a>,
    pub shift_ty: Type<'a>,
    pub input_zp_ty: Type<'a>,
    pub output_zp_ty: Type<'a>,
    pub output: Type<'a>,
}
