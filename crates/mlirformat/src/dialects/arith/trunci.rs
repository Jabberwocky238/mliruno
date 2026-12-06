use super::*;

#[mlir::op(
    "arith.trunci",
    format = "$in (`overflow` `` $overflowFlags^)? attr-dict `:` type($in) `to` type($out)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct TruncI {
    #[name = "in"]
    pub input: ValueId,
    #[name = "overflowFlags"]
    #[attr(dialect = "arith.overflow", default = "<none>")]
    pub overflow_flags: Option<Attribute<'static>>,
    pub out: Type<'static>,
}
