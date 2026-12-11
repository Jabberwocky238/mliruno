use super::*;

/// Reciprocal square root (fast approximation)
#[mlir::op(
    "nvvm.rsqrt",
    format = "$src attr-dict `:` type($src)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct RsqrtOp {
    pub src: ValueId,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
