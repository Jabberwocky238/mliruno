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
    #[attr(dialect = "nvvm.fp_rnd_mode", default = "<NONE>")]
    pub rounding: Option<Attr>,
    #[attr(default = "false")]
    pub approx: Option<Attr>,
    #[attr(default = "false")]
    pub ftz: Option<Attr>,
    pub out: Ty,
}
