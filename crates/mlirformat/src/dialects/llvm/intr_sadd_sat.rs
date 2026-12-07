use super::*;

#[mlir::op(
    "llvm.intr.sadd.sat",
    format = "`(` $a `,` $b `)` attr-dict `:` functional-type($a $b, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct SAddSat {
    pub a: ValueId,
    pub b: ValueId,
    pub res: Type<'static>,
}
