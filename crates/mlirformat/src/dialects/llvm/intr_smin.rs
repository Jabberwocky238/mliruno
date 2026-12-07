use super::*;

#[mlir::op(
    "llvm.intr.smin",
    format = "`(` $a `,` $b `)` attr-dict `:` functional-type($a $b, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct SMinOp {
    pub a: ValueId,
    pub b: ValueId,
    pub res: Type<'static>,
}
