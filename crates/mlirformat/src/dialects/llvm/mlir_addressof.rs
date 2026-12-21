use super::*;

#[mlir::op(
    "llvm.mlir.addressof",
    format = "$global_name attr-dict `:` qualified(type($res))",
    traits(Pure, ConstantLike, LLVM_AnyPointer(res))
)]
pub struct AddressOfOp {
    pub global_name: Attribute<'static>,
    pub res: Ty,
}
