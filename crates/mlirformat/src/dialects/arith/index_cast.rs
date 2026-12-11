use super::*;

#[mlir::op(
    "arith.index_cast",
    format = "$in attr-dict `:` type($in) `to` type($out)",
    traits(SameInputOutputTensorDims(input, out), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable, IndexCastLike(input, out), IndexCastCompatible(input, out), Elementwise)
)]
pub struct IndexCast {
    #[name = "in"]
    pub input: ValueId,
    pub out: Type<'static>,
}
