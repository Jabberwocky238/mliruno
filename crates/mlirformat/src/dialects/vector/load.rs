use super::*;

#[mlir::op(
    "vector.load",
    format = "$base `[` $indices `]` attr-dict `:` type($base) `,` type($result)",
    results(result)
)]
pub struct LoadOp {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[attr(default = "false", optional)]
    pub nontemporal: Option<Attribute<'static>>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    pub base_ty: Type<'static>,
    #[dtype(is = index)]
    pub indices_ty: Type<'static>,
    pub result: Type<'static>,
}
