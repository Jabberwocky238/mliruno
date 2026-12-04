use super::*;

#[mlir::op("arith.minimumf", format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects(), ods("fastmath" = C::Dialect("arith.fastmath")))]
pub struct MinimumF<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[attr(name = "fastmath", dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub result: Type<'a>,
}
