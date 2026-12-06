use super::*;

#[mlir::op(
    "llvm.intr.masked.store",
    format = "$value `,` $data `,` $mask attr-dict `:` type($value) `,` type($mask) `into` qualified(type($data))"
)]
pub struct MaskedStoreOp {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(data_ty)]
    pub data: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[attr(int = "i32")]
    pub alignment: Attribute<'static>,
    pub nontemporal: bool,
    pub value_ty: Type<'static>,
    pub data_ty: Type<'static>,
    pub mask_ty: Type<'static>,
}
