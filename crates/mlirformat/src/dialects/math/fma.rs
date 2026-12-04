use super::*;

#[mlir::op("math.fma", format = "$a `,` $b `,` $c ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects(), ods("fastmath" = C::Dialect("arith.fastmath"), "roundingmode" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2, 3, 4]) }))]
pub struct FmaOp<'a> {
    #[slot(result)]
    pub a: ValueId,
    #[slot(result)]
    pub b: ValueId,
    #[slot(result)]
    pub c: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub roundingmode: Option<crate::arith::RoundingMode>,
    pub result: Type<'a>,
}
