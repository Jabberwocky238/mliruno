use super::*;

#[mlir::op(
    "arith.extui",
    format = "$in (`nneg` $nonNeg^)? attr-dict `:` type($in) `to` type($out)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct ExtUI {
    #[name = "in"]
    pub input: ValueId,
    #[name = "nonNeg"]
    #[attr]
    pub non_neg: bool,
    pub out: Type<'static>,
}
