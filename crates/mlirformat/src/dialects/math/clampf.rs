use super::*;

#[mlir::op(
    "math.clampf",
    format = "$operand `to` ` ` `[` $min `,` $max `]` (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct ClampFOp {
    #[slot(result)]
    pub operand: ValueId,
    #[slot(result)]
    pub min: ValueId,
    #[slot(result)]
    pub max: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'static>>,
    pub result: Type<'static>,
}
