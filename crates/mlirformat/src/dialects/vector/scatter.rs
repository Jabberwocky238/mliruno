use super::*;

#[mlir::op(
    "vector.scatter",
    format = "$base `[` $offsets `]` `[` $indices `]` `,` $mask `,` $valueToStore attr-dict `:` type($base) `,` type($indices) `,` type($mask) `,` type($valueToStore) (`->` type($result)^)?",
    results(result)
)]
pub struct ScatterOp {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(offsets_ty)]
    pub offsets: Vec<ValueId>,
    #[slot(indices_ty)]
    pub indices: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(value_to_store_ty, name = "valueToStore")]
    pub value_to_store: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    pub base_ty: Type<'static>,
    #[dtype(is = index)]
    pub offsets_ty: Type<'static>,
    pub indices_ty: Type<'static>,
    pub mask_ty: Type<'static>,
    pub value_to_store_ty: Type<'static>,
    pub result: Vec<Type<'static>>,
}
