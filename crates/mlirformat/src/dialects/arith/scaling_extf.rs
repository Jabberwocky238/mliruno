use super::*;

#[mlir::op(
    "arith.scaling_extf",
    format = "$in `,` $scale (`fastmath` `` $fastmath^)? attr-dict `:` type($in) `,` type($scale) `to` type($out)",
    results(out)
)]
pub struct ScalingExtF {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attribute<'static>>,
    pub in_ty: Type<'static>,
    pub scale_ty: Type<'static>,
    pub out: Type<'static>,
}
