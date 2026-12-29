use crate::dialects::nvvm::FPRoundingMode;
use super::*;

use mlircontext::Attr;

/// Extend floating-point to wider floating-point
#[mlir::op(
    "nvgpu.extf",
    format = "$in attr-dict `:` type($in) `to` type($out)",
    traits(Pure, NvgpuExtf(in_, rnd, relu, out), AnyTypeOf<NVGPU_FloatLike>(in_), AnyTypeOf<NVGPU_FloatLike>(out))
)]
pub struct ExtfOp {
    #[name = "in"]
    pub in_: ValueId,
    #[attr(default = "rn")]
    pub rnd: Option<FPRoundingMode>,
    #[attr(default = "false")]
    pub relu: Option<Attr>,
    pub out: Ty,
}
