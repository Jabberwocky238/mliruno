use super::*;

#[mlir::op(
    "complex.rsqrt",
    format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct RsqrtOp {
    #[slot(result)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'static>>,
    pub result: Type<'static>,
}
