use super::*;

#[mlir::op(
    "arith.bitcast",
    format = "$in attr-dict `:` type($in) `to` type($out)",
    traits(SameInputOutputTensorDims(input, out), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable, BitcastLike(input, out), BitcastCompatible(input, out), Elementwise)
)]
pub struct Bitcast {
    #[name = "in"]
    pub input: ValueId,
    pub out: Type<'static>,
}
