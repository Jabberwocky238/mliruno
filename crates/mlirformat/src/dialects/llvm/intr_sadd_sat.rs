use super::*;

#[mlir::op(
    "llvm.intr.sadd.sat",
    format = "`(` $a `,` $b `)` attr-dict `:` functional-type($a $b, $res)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct SAddSat {
    pub a: ValueId,
    pub b: ValueId,
    pub res: Ty,
}
