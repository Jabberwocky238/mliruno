use super::*;

#[mlir::op(
    "llvm.intr.fshl",
    format = "`(` $a `,` $b `,` $c `)` attr-dict `:` functional-type($a $b $c, $res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct FshlOp {
    #[slot(res)]
    pub a: ValueId,
    #[slot(res)]
    pub b: ValueId,
    #[slot(res)]
    pub c: ValueId,
    pub res: Type<'static>,
}
