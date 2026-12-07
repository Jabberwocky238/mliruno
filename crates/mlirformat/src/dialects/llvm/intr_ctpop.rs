use super::*;

#[mlir::op(
    "llvm.intr.ctpop",
    format = "`(` $in `)` attr-dict `:` functional-type($in, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct CtPopOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Type<'static>,
}
