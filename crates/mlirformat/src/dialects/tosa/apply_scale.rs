#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.apply_scale`: Rescale scalar operator for Tosa tensor operators
///
/// Applies rescaling for fixed point values. This behavior is replicated in
/// multiple quantized operations (mul, convolution, rescale, matmul, pooling).
///
/// The commonplace implementation is to use i64 operations to avoid integer
/// overflow with target specific implementations can use native operations to
/// avoid wider than necessary types.
///
/// Generic form only (custom C++ syntax).
#[mlir::op("tosa.apply_scale", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, Scalarizable, Tensorizable, TosaOp, TosaResolvableShapeOperands, Vectorizable), effects(), ods("rounding_mode" = C::DialectCases("tosa.rounding_mode", Pick::OneOf(&["SINGLE_ROUND", "INEXACT_ROUND", "DOUBLE_ROUND"]))))]
pub struct ApplyScaleOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(multiplier_ty)]
    pub multiplier: ValueId,
    #[slot(shift_ty)]
    pub shift: ValueId,
    #[attr(dialect = "tosa.rounding_mode")]
    pub rounding_mode: Attribute<'a>,
    pub value_ty: Type<'a>,
    pub multiplier_ty: Type<'a>,
    pub shift_ty: Type<'a>,
    pub output: Type<'a>,
}
