use super::*;

#[mlir::op("math.clampf", format = "$operand `to` ` ` `[` $min `,` $max `]` (`fastmath` `` $fastmath^)? attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects(), ods("fastmath" = C::Dialect("arith.fastmath")))]
pub struct ClampFOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    #[slot(result)]
    pub min: ValueId,
    #[slot(result)]
    pub max: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub result: Type<'a>,
}
