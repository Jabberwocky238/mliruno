use super::*;

#[mlir::op(
    "llvm.intr.masked.load",
    format = "$data `,` $mask (`,` $pass_thru^)? attr-dict `:` functional-type($data $mask $pass_thru, $res)",
    results(res)
)]
pub struct MaskedLoadOp {
    #[slot(data_ty)]
    pub data: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(pass_thru_ty)]
    pub pass_thru: Vec<ValueId>,
    #[attr(int = "i32")]
    pub alignment: Attribute<'static>,
    pub nontemporal: bool,
    pub data_ty: Type<'static>,
    pub mask_ty: Type<'static>,
    pub pass_thru_ty: Vec<Type<'static>>,
    pub res: Type<'static>,
}
