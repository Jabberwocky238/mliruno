use super::*;

/// Base-2 logarithm (fast approximation)
#[mlir::op(
    "nvvm.log2",
    format = "$src attr-dict `:` type($src)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Log2Op {
    pub src: ValueId,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'static>>,
    #[dtype(is = f32)]
    pub res: Type<'static>,
}
