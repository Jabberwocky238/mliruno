use super::*;

#[mlir::op("arith.trunci", format = "$in (`overflow` `` $overflowFlags^)? attr-dict `:` type($in) `to` type($out)", results(out), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable), effects(), ods("overflowFlags" = C::Dialect("arith.overflow")))]
pub struct TruncI<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[attr(dialect = "arith.overflow", default = "<none>", name = "overflowFlags")]
    pub overflow_flags: Option<Attribute<'a>>,
    pub in_ty: Type<'a>,
    pub out: Type<'a>,
}
