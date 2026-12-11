use super::*;

#[mlir::op(
    "arith.scaling_truncf",
    format = "$in `,` $scale ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($in) `,` type($scale) `to` type($out)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, Scalarizable, Tensorizable, Vectorizable, Elementwise)
)]
pub struct ScalingTruncF {
    #[name = "in"]
    pub input: ValueId,
    pub scale: ValueId,
    pub roundingmode: Option<RoundingMode>,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attribute<'static>>,
    pub out: Type<'static>,
}
