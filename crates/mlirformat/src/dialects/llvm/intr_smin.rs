use super::*;

#[mlir::op(
    "llvm.intr.smin",
    format = "`(` $a `,` $b `)` attr-dict `:` functional-type($a $b, $res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct SMinOp {
    #[slot(res)]
    pub a: ValueId,
    #[slot(res)]
    pub b: ValueId,
    pub res: Type<'static>,
}
