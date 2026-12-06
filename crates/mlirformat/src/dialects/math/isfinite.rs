use super::*;

#[mlir::op(
    "math.isfinite",
    format = "$operand (`fastmath` `` $fastmath^)? attr-dict `:` type($operand)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct IsFiniteOp {
    #[slot(ty)]
    pub operand: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'static>>,
    pub ty: Type<'static>,
    #[dtype(i1 = ty)]
    pub result: Type<'static>,
}
