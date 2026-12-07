use super::*;

#[mlir::op(
    "llvm.intr.sshl.sat",
    format = "`(` $a `,` $b `)` attr-dict `:` functional-type($a $b, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct SSHLSat {
    pub a: ValueId,
    pub b: ValueId,
    pub res: Type<'static>,
}
