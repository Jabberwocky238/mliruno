use super::*;

#[mlir::op(
    "llvm.intr.sshl.sat",
    format = "`(` $a `,` $b `)` attr-dict `:` functional-type($a $b, $res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType)
)]
pub struct SSHLSat {
    #[slot(res)]
    pub a: ValueId,
    #[slot(res)]
    pub b: ValueId,
    pub res: Type<'static>,
}
