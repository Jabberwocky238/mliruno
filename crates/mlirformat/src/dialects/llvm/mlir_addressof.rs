use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.mlir.addressof",
    format = "$global_name attr-dict `:` qualified(type($res))",
    traits(Pure, ConstantLike, LLVM_AnyPointer(res))
)]
pub struct AddressOfOp {
    pub global_name: Attr,
    pub res: Ty,
}
