use super::*;

/// The reciprocal calculation for vector types
#[mlir::op(
    "nvgpu.rcp",
    format = "$in attr-dict `:` type($out)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType, Rcp(rounding, approx, ftz))
)]
pub struct RcpOp {
    #[name = "in"]
    pub in_: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode", default = "<NONE>")]
    pub rounding: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub approx: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'static>>,
    pub out: Type<'static>,
}
