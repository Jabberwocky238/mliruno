use super::*;

#[mlir::op(
    "arith.convertf",
    format = "$in ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($in) `to` type($out)",
    results(out)
)]
pub struct ConvertF {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[attr(int = "i32")]
    pub roundingmode: Option<RoundingMode>,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attribute<'static>>,
    pub in_ty: Type<'static>,
    pub out: Type<'static>,
}
