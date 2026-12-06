use super::*;

#[mlir::op(
    "arith.bitcast",
    format = "$in attr-dict `:` type($in) `to` type($out)",
    results(out),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct Bitcast {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    pub in_ty: Type<'static>,
    pub out: Type<'static>,
}
