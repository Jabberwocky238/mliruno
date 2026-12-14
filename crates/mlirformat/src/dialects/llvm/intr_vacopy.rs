use super::*;

#[mlir::op(
    "llvm.intr.vacopy",
    format = "$src_list `to` $dest_list attr-dict `:` qualified(type($dest_list)) `,` qualified(type($src_list))",
    traits(LLVM_AnyPointer(dest_list), LLVM_AnyPointer(src_list))
)]
pub struct VaCopyOp {
    pub dest_list: ValueId,
    pub src_list: ValueId,
}
