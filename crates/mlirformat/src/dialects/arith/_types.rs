use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum RoundingMode {
    to_nearest_even,
    downward,
    upward,
    toward_zero,
    to_nearest_away,
}

#[mlir::op(
    "arith.truncf",
    format = "$in ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($in) `to` type($out)",
    results(out)
)]
pub struct TruncF<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[attr(int = "i32")]
    pub roundingmode: Option<RoundingMode>,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attribute<'a>>,
    pub in_ty: Type<'a>,
    pub out: Type<'a>,
}

#[mlir::op(
    "arith.convertf",
    format = "$in ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($in) `to` type($out)",
    results(out)
)]
pub struct ConvertF<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[attr(int = "i32")]
    pub roundingmode: Option<RoundingMode>,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attribute<'a>>,
    pub in_ty: Type<'a>,
    pub out: Type<'a>,
}

#[mlir::op(
    "arith.scaling_extf",
    format = "$in `,` $scale (`fastmath` `` $fastmath^)? attr-dict `:` type($in) `,` type($scale) `to` type($out)",
    results(out)
)]
pub struct ScalingExtF<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attribute<'a>>,
    pub in_ty: Type<'a>,
    pub scale_ty: Type<'a>,
    pub out: Type<'a>,
}

#[mlir::op(
    "arith.scaling_truncf",
    format = "$in `,` $scale ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($in) `,` type($scale) `to` type($out)",
    results(out)
)]
pub struct ScalingTruncF<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(int = "i32")]
    pub roundingmode: Option<RoundingMode>,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attribute<'a>>,
    pub in_ty: Type<'a>,
    pub scale_ty: Type<'a>,
    pub out: Type<'a>,
}
