use super::*;

#[mlir::op(
    "transform.type_conversion.tensor.cast_shape_dynamic_dims",
    format = "(`ignore_dynamic_info` $ignore_dynamic_info^)? attr-dict"
)]
pub struct TypeConversionCastShapeDynamicDimsOp {
    #[attr]
    pub ignore_dynamic_info: bool,
}
