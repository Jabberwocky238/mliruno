use super::*;

#[mlir::op(
    "arith.extf",
    format = "$in (`fastmath` `` $fastmath^)? attr-dict `:` type($in) `to` type($out)",
    traits(SameInputOutputTensorDims(input, out), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable, FloatLike(input, out), FloatWider(input, out), Elementwise)
)]
pub struct ExtF {
    #[name = "in"]
    pub input: ValueId,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attribute<'static>>,
    pub out: Type<'static>,
}
