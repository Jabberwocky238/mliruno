use super::*;

#[mlir::op(
    "arith.index_castui",
    format = "$in (`nneg` $nonNeg^)? attr-dict `:` type($in) `to` type($out)",
    traits(SameInputOutputTensorDims(input, out), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable, IndexCastLike(input, out), IndexCastCompatible(input, out), Elementwise)
)]
pub struct IndexCastUI {
    #[name = "in"]
    pub input: ValueId,
    #[name = "nonNeg"]
    pub non_neg: bool,
    pub out: Type<'static>,
}
