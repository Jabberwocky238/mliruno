use crate::dialects::nvvm::FPRoundingMode;
use super::*;

use mlircontext::Attr;

/// The reciprocal calculation for vector types
#[mlir::op(
    "nvgpu.rcp",
    format = "$in attr-dict `:` type($out)",
    traits(Pure, SameOperandsAndResultType, Rcp(rounding, approx, ftz))
)]
pub struct RcpOp {
    #[name = "in"]
    pub in_: ValueId,
    #[attr(default = "none")]
    pub rounding: Option<FPRoundingMode>,
    #[attr(default = "false")]
    pub approx: Option<Attr>,
    #[attr(default = "false")]
    pub ftz: Option<Attr>,
    pub out: Ty,
}
