use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.blockaddress",
    format = "$block_addr attr-dict `:` qualified(type($res))",
    traits(Pure, ConstantLike, LLVM_AnyPointer(res)),
    verify(BlockAddress(block_addr))
)]
pub struct BlockAddressOp {
    #[attr(dialect = "llvm.blockaddress")]
    pub block_addr: Attr,
    pub res: Ty,
}
