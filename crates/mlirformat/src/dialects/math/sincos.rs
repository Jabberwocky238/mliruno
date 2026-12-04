use super::*;

#[mlir::op("math.sincos", format = "$operand (`fastmath` `` $fastmath^)? attr-dict `:` type($operand)", results(sin, cos), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects(), ods("fastmath" = C::Dialect("arith.fastmath")))]
pub struct SincosOp<'a> {
    #[slot(sin)]
    pub operand: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub sin: Type<'a>,
    #[dtype(eq = sin)]
    pub cos: Type<'a>,
}
