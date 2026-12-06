use super::*;

#[mlir::op(
    "llvm.intr.vacopy",
    format = "$src_list `to` $dest_list attr-dict `:` qualified(type($dest_list)) `,` qualified(type($src_list))"
)]
pub struct VaCopyOp {
    #[slot(dest_list_ty)]
    pub dest_list: ValueId,
    #[slot(src_list_ty)]
    pub src_list: ValueId,
    pub dest_list_ty: Type<'static>,
    pub src_list_ty: Type<'static>,
}
