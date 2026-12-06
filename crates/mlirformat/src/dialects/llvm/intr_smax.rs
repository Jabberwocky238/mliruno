use super::*;

#[mlir::op(
    "llvm.intr.smax",
    format = "`(` $a `,` $b `)` attr-dict `:` functional-type($a $b, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct SMaxOp {
    pub a: ValueId,
    pub b: ValueId,
    pub res: Type<'static>,
}
