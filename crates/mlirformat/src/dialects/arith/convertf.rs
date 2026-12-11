use super::*;

#[mlir::op(
    "arith.convertf",
    format = "$in ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($in) `to` type($out)",
    traits(SameInputOutputTensorDims(input, out), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable, FloatLike(input, out), ConvertFCompatible(input, out), Elementwise)
)]
pub struct ConvertF {
    #[name = "in"]
    pub input: ValueId,
    pub roundingmode: Option<RoundingMode>,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attribute<'static>>,
    pub out: Type<'static>,
}
