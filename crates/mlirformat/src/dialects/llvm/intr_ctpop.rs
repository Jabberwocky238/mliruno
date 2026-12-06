use super::*;

#[mlir::op(
    "llvm.intr.ctpop",
    format = "`(` $in `)` attr-dict `:` functional-type($in, $res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct CtPopOp {
    #[slot(res, name = "in")]
    pub in_: ValueId,
    pub res: Type<'static>,
}
