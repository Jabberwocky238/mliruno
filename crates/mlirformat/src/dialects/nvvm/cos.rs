use super::*;

/// Cosine (fast approximation)
#[mlir::op(
    "nvvm.cos",
    format = "$src attr-dict `:` type($src)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct CosOp {
    pub src: ValueId,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'static>>,
    #[dtype(is = f32)]
    pub res: Type<'static>,
}
