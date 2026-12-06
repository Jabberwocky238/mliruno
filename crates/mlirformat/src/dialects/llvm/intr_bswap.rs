use super::*;

#[mlir::op(
    "llvm.intr.bswap",
    format = "`(` $in `)` attr-dict `:` functional-type($in, $res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct ByteSwapOp {
    #[slot(res, name = "in")]
    pub in_: ValueId,
    pub res: Type<'static>,
}
