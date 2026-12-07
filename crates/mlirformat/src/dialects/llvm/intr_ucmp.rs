use super::*;

#[mlir::op(
    "llvm.intr.ucmp",
    format = "`(` $a `,` $b `)` attr-dict `:` functional-type($a $b, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameTypeOperands)
)]
pub struct UCmpOp {
    pub a: ValueId,
    pub b: ValueId,
    pub res: Type<'static>,
}
