use super::*;

#[mlir::op(
    "llvm.intr.uadd.sat",
    format = "`(` $a `,` $b `)` attr-dict `:` functional-type($a $b, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct UAddSat {
    pub a: ValueId,
    pub b: ValueId,
    pub res: Type<'static>,
}
