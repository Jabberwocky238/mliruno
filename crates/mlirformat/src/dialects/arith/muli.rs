use super::*;

#[mlir::op("arith.muli", format = "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects(), ods("overflowFlags" = C::Dialect("arith.overflow")))]
pub struct MulI<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[attr(name = "overflowFlags", dialect = "arith.overflow", default = "<none>")]
    pub overflow_flags: Option<Attribute<'a>>,
    pub result: Type<'a>,
}
