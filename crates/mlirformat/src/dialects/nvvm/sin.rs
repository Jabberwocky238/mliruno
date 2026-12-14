use super::*;

/// Sine (fast approximation)
#[mlir::op(
    "nvvm.sin",
    format = "$src attr-dict `:` type($src)",
    traits(BoolAttr(ftz), F32(src, res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct SinOp {
    pub src: ValueId,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'static>>,
    #[dtype(is = f32)]
    pub res: Type<'static>,
}
