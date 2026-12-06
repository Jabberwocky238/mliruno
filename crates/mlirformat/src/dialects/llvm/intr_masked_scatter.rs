use super::*;

#[mlir::op(
    "llvm.intr.masked.scatter",
    format = "$value `,` $ptrs `,` $mask attr-dict `:` type($value) `,` type($mask) `into` type($ptrs)"
)]
pub struct masked_scatter {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(ptrs_ty)]
    pub ptrs: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[attr(int = "i32")]
    pub alignment: Attribute<'static>,
    pub value_ty: Type<'static>,
    pub ptrs_ty: Type<'static>,
    pub mask_ty: Type<'static>,
}
