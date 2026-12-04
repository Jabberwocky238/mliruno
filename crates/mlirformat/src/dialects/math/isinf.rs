use super::*;

#[mlir::op("math.isinf", format = "$operand (`fastmath` `` $fastmath^)? attr-dict `:` type($operand)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, Scalarizable, Tensorizable, Vectorizable), effects(), ods("fastmath" = C::Dialect("arith.fastmath")))]
pub struct IsInfOp<'a> {
    #[slot(ty)]
    pub operand: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
    #[dtype(i1 = ty)]
    pub result: Type<'a>,
}
