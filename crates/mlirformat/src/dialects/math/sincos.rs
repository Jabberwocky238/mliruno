use super::*;

#[mlir::op(
    "math.sincos",
    format = "$operand (`fastmath` `` $fastmath^)? attr-dict `:` type($operand)",
    results(
        sin,
        cos
    ),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct SincosOp {
    #[slot(sin)]
    pub operand: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'static>>,
    pub sin: Type<'static>,
    #[dtype(eq = sin)]
    pub cos: Type<'static>,
}
