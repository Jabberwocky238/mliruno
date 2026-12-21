use super::*;

#[mlir::op(
    "llvm.intr.umax",
    format = "`(` $a `,` $b `)` attr-dict `:` functional-type($a $b, $res)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct UMaxOp {
    pub a: ValueId,
    pub b: ValueId,
    pub res: Ty,
}
