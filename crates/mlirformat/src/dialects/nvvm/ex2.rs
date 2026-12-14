use super::*;

/// Base-2 exponential (fast approximation)
#[mlir::op(
    "nvvm.ex2",
    format = "$src attr-dict `:` type($src)",
    traits(BoolAttr(ftz), F32(src, res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Ex2Op {
    pub src: ValueId,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'static>>,
    #[dtype(is = f32)]
    pub res: Type<'static>,
}
