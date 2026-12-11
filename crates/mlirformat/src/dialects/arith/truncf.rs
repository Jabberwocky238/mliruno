use super::*;

#[mlir::op(
    "arith.truncf",
    format = "$in ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($in) `to` type($out)",
    traits(SameInputOutputTensorDims(input, out), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable, FloatLike(input, out), FloatNarrower(input, out), Elementwise)
)]
pub struct TruncF {
    #[name = "in"]
    pub input: ValueId,
    pub roundingmode: Option<RoundingMode>,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attribute<'static>>,
    pub out: Type<'static>,
}
