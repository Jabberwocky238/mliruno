use super::*;

#[mlir::op(
    "vector.gather",
    format = "$base `[` $offsets `]` `[` $indices `]` `,` $mask `,` $pass_thru attr-dict `:` type($base) `,` type($indices) `,` type($mask) `,` type($pass_thru) `into` type($result)",
    results(result)
)]
pub struct GatherOp {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(offsets_ty)]
    pub offsets: Vec<ValueId>,
    #[slot(indices_ty)]
    pub indices: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(pass_thru_ty)]
    pub pass_thru: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    pub base_ty: Type<'static>,
    #[dtype(is = index)]
    pub offsets_ty: Type<'static>,
    pub indices_ty: Type<'static>,
    pub mask_ty: Type<'static>,
    pub pass_thru_ty: Type<'static>,
    pub result: Type<'static>,
}
