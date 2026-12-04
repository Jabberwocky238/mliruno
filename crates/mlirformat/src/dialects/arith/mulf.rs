use super::*;

#[mlir::op("arith.mulf", format = "$lhs `,` $rhs ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects(), ods("fastmath" = C::Dialect("arith.fastmath"), "roundingmode" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2, 3, 4]) }))]
pub struct MulF<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub roundingmode: Option<RoundingMode>,
    pub result: Type<'a>,
}
