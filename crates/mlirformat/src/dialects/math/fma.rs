use super::*;

#[mlir::op(
    "math.fma",
    format = "$a `,` $b `,` $c ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct FmaOp {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'static>>,
    #[attr(int = "i32")]
    pub roundingmode: Option<crate::dialects::arith::RoundingMode>,
    pub result: Type<'static>,
}
