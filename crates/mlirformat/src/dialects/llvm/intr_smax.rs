use super::*;

#[mlir::op(
    "llvm.intr.smax",
    format = "`(` $a `,` $b `)` attr-dict `:` functional-type($a $b, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct SMaxOp {
    pub a: ValueId,
    pub b: ValueId,
    pub res: Type<'static>,
}
