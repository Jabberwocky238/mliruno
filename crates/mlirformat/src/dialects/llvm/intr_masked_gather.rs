use super::*;

#[mlir::op(
    "llvm.intr.masked.gather",
    format = "$ptrs `,` $mask (`,` $pass_thru^)? attr-dict `:` functional-type($ptrs $mask $pass_thru, $res)",
    results(res)
)]
pub struct masked_gather {
    #[slot(ptrs_ty)]
    pub ptrs: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(pass_thru_ty)]
    pub pass_thru: Vec<ValueId>,
    #[attr(int = "i32")]
    pub alignment: Attribute<'static>,
    pub ptrs_ty: Type<'static>,
    pub mask_ty: Type<'static>,
    pub pass_thru_ty: Vec<Type<'static>>,
    pub res: Type<'static>,
}
