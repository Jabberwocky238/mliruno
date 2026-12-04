#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.resize`: Resize operation, supports various resize/upsample modes.
///
/// Resizes a tensor. Resize is only allowed in the H and W dimensions.
///
/// The height dimension is scaled by factor (scale_y_n/scale_y_d). The width
/// dimension is scaled by factor (scale_x_n/scale_x_d).
///
/// The NEAREST_NEIGHBOR mode returns the value of the input tensor closest to
/// the calculated sample position for both floating-point and integer data
/// formats.
///
/// Floating-point BILINEAR mode returns a bilinearly interpolated output value
/// based on the four closest input sample positions.
///
/// For integer BILINEAR interpolation mode, the output value must be scaled by
/// 1/(scale_y_n * scale_x_n) in a following operation to complete the
/// interpolation (for example with a RESCALE operator).
///
/// The output dimensions can be derived from the input dimensions by inverting
/// the scale as described in the pseudocode. The [border_y, border_x] values
/// adjust the output size to allow fractional sampling beyond integer input
/// position (IH - 1,IW - 1).
///
/// The limit MAX_SCALE is applied to each scale ratio after reduction of the
/// ratio. Individual scale numerator and denominator values are allowed to be
/// larger than MAX_SCALE.
///
/// Generic form only (custom C++ syntax).
#[mlir::op("tosa.resize", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, TosaOp, TosaResolvableShapeOperands), effects(), ods("mode" = C::DialectCases("tosa.resize_mode", Pick::OneOf(&["NEAREST_NEIGHBOR", "BILINEAR"]))), kinds(operands = [K::Tensor, K::Any, K::Any, K::Any], results = [K::Tensor]))]
pub struct ResizeOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[slot(offset_ty)]
    pub offset: ValueId,
    #[slot(border_ty)]
    pub border: ValueId,
    #[attr(dialect = "tosa.resize_mode")]
    pub mode: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub scale_ty: Type<'a>,
    pub offset_ty: Type<'a>,
    pub border_ty: Type<'a>,
    pub output: Type<'a>,
}
