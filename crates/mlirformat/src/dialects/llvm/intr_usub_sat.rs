use super::*;

#[mlir::op(
    "llvm.intr.usub.sat",
    format = "`(` $a `,` $b `)` attr-dict `:` functional-type($a $b, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct USubSat {
    pub a: ValueId,
    pub b: ValueId,
    pub res: Type<'static>,
}
