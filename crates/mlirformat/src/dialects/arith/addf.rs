use super::*;

#[mlir::op(
    "arith.addf",
    format = "$lhs `,` $rhs ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
    traits(Pure, IsCommutative, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable, FloatLike(lhs, rhs, result), Elementwise)
)]
pub struct AddF {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'static>>,
    pub roundingmode: Option<RoundingMode>,
    pub result: Ty,
}
