use super::*;

#[mlir::op(
    "llvm.intr.arithmetic.fence",
    format = "`(` $in `)` attr-dict `:` functional-type($in, $res)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct ArithmeticFenceOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Ty,
}
