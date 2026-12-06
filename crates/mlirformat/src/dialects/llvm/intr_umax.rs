use super::*;

#[mlir::op(
    "llvm.intr.umax",
    format = "`(` $a `,` $b `)` attr-dict `:` functional-type($a $b, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct UMaxOp {
    pub a: ValueId,
    pub b: ValueId,
    pub res: Type<'static>,
}
