use super::*;

#[mlir::op(
    "arith.bitcast",
    format = "$in attr-dict `:` type($in) `to` type($out)",
    traits(SameInputOutputTensorDims(input, out), Pure, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable, BitcastLike(input, out), ArithBitcastCompatible(input, out), Elementwise)
)]
pub struct Bitcast {
    #[name = "in"]
    pub input: ValueId,
    pub out: Ty,
}
