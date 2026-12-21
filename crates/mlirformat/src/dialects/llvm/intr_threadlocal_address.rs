use super::*;

#[mlir::op(
    "llvm.intr.threadlocal.address",
    generic_only,
    traits(Pure, LLVM_AnyPointer(global), LLVM_Type(res))
)]
pub struct ThreadlocalAddressOp {
    pub global: ValueId,
    pub res: Ty,
}
