use super::*;

#[mlir::op(
    "complex.neg",
    format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct NegOp {
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'static>>,
    pub result: Type<'static>,
}
