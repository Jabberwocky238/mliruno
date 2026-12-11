use super::*;

/// Performs floating point fused multiply-add operation with support for mixed precision operands
#[mlir::op(
    "nvvm.fma",
    format = "$a `,` $b `,` $c attr-dict `:` type($a)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct FmaOp {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode")]
    pub rnd: Attribute<'static>,
    #[attr(dialect = "nvvm.sat_mode", default = "<NONE>")]
    pub sat: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub oob: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
