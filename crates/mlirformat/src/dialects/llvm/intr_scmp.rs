use super::*;

#[mlir::op(
    "llvm.intr.scmp",
    format = "`(` $a `,` $b `)` attr-dict `:` functional-type($a $b, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameTypeOperands)
)]
pub struct SCmpOp {
    pub a: ValueId,
    pub b: ValueId,
    pub res: Type<'static>,
}
