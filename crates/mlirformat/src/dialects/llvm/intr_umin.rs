use super::*;

#[mlir::op(
    "llvm.intr.umin",
    format = "`(` $a `,` $b `)` attr-dict `:` functional-type($a $b, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct UMinOp {
    pub a: ValueId,
    pub b: ValueId,
    pub res: Type<'static>,
}
