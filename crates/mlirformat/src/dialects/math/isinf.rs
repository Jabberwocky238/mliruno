use super::*;

#[mlir::op(
    "math.isinf",
    format = "$operand (`fastmath` `` $fastmath^)? attr-dict `:` type($operand)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct IsInfOp {
    pub operand: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'static>>,
    #[dtype(i1 = operand)]
    pub result: Type<'static>,
}
