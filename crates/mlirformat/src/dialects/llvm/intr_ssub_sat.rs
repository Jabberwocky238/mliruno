use super::*;

#[mlir::op(
    "llvm.intr.ssub.sat",
    format = "`(` $a `,` $b `)` attr-dict `:` functional-type($a $b, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct SSubSat {
    pub a: ValueId,
    pub b: ValueId,
    pub res: Type<'static>,
}
