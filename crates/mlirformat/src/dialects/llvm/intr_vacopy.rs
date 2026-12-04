#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.intr.vacopy`: Copies the current argument position from `src_list` to `dest_list`.
#[mlir::op("llvm.intr.vacopy", format = "$src_list `to` $dest_list attr-dict `:` qualified(type($dest_list)) `,` qualified(type($src_list))")]
pub struct VaCopyOp<'a> {
    #[slot(dest_list_ty)]
    pub dest_list: ValueId,
    #[slot(src_list_ty)]
    pub src_list: ValueId,
    pub dest_list_ty: Type<'a>,
    pub src_list_ty: Type<'a>,
}
