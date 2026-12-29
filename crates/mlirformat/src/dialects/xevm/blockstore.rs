use super::*;

/// subgroup block store
#[mlir::op(
    "xevm.blockstore",
    format = "operands prop-dict attr-dict `:` `(` type(operands) `)`",
    traits(LLVM_AnyPointer(ptr), AnyTypeOf<XeVM_1DBlockOperand>(val), BlockStore(val), Writes(ptr))
)]
pub struct BlockStoreOp {
    pub ptr: ValueId,
    pub val: ValueId,
    pub cache_control: Option<StoreCacheControl>,
}
