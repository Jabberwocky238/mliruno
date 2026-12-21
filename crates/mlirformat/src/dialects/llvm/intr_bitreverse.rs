use super::*;

#[mlir::op(
    "llvm.intr.bitreverse",
    format = "`(` $in `)` attr-dict `:` functional-type($in, $res)",
    traits(Pure, SameOperandsAndResultType)
)]
pub struct BitReverseOp {
    #[name = "in"]
    pub in_: ValueId,
    pub res: Ty,
}
