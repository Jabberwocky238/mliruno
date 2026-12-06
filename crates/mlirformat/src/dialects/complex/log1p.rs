use super::*;

#[mlir::op(
    "complex.log1p",
    format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct Log1pOp {
    #[slot(result)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'static>>,
    pub result: Type<'static>,
}
