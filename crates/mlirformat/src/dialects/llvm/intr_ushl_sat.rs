use super::*;

#[mlir::op(
    "llvm.intr.ushl.sat",
    format = "`(` $a `,` $b `)` attr-dict `:` functional-type($a $b, $res)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct USHLSat {
    pub a: ValueId,
    pub b: ValueId,
    pub res: Ty,
}
