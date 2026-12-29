use super::*;

use mlircontext::Attr;

/// subgroup block store
#[mlir::op(
    "xevm.blockstore",
    format = "operands prop-dict attr-dict `:` `(` type(operands) `)`",
    traits(LLVM_AnyPointer(ptr), AnyTypeOf<XeVM_1DBlockOperand>(val), BlockStore(val), Writes(ptr))
)]
pub struct BlockStoreOp {
    pub ptr: ValueId,
    pub val: ValueId,
    #[attr(dialect = "xevm.store_cache_control")]
    pub cache_control: Option<Attr>,
}
