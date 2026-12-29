use crate::dialects::nvvm::SaturationMode;
use crate::dialects::nvvm::FPRoundingMode;
use super::*;

use mlircontext::Attr;

/// Truncate floating-point to narrower floating-point
#[mlir::op(
    "nvgpu.truncf",
    format = "$in (`,` $random_bits^)? attr-dict `:` type($in) `to` type($out)",
    traits(Pure, NvgpuTruncf(in_, rnd, random_bits, out), AnyTypeOf<NVGPU_FloatLike>(in_), AnyTypeOf<NVGPU_FloatLike>(out), NvgpuSatMode(sat))
)]
pub struct TruncfOp {
    #[name = "in"]
    pub in_: ValueId,
    #[attr(default = "rn")]
    pub rnd: Option<FPRoundingMode>,
    #[attr(default = "satfinite")]
    pub sat: Option<SaturationMode>,
    #[attr(default = "false")]
    pub relu: Option<Attr>,
    #[dtype(is = i32)]
    pub random_bits: Option<ValueId>,
    pub out: Ty,
}
