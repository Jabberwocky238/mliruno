use super::*;

#[mlir::op(
    "llvm.intr.smax",
    format = "`(` $a `,` $b `)` attr-dict `:` functional-type($a $b, $res)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct SMaxOp {
    pub a: ValueId,
    pub b: ValueId,
    pub res: Ty,
}
