use super::*;

#[mlir::op("math.copysign", format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects(), ods("fastmath" = C::Dialect("arith.fastmath")))]
pub struct CopySignOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub result: Type<'a>,
}
