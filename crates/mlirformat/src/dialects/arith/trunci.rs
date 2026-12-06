use super::*;

#[mlir::op(
    "arith.trunci",
    format = "$in (`overflow` `` $overflowFlags^)? attr-dict `:` type($in) `to` type($out)",
    results(out),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct TruncI {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[attr(dialect = "arith.overflow", default = "<none>", name = "overflowFlags")]
    pub overflow_flags: Option<Attribute<'static>>,
    pub in_ty: Type<'static>,
    pub out: Type<'static>,
}
