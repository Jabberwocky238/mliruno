use super::*;

#[mlir::op(
    "llvm.intr.bswap",
    format = "`(` $in `)` attr-dict `:` functional-type($in, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct ByteSwapOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Type<'static>,
}
