use super::*;

#[mlir::op(
    "llvm.blockaddress",
    format = "$block_addr attr-dict `:` qualified(type($res))",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike, NoMemoryEffect, LLVM_AnyPointer(res), BlockAddress(block_addr))
)]
pub struct BlockAddressOp {
    #[attr(dialect = "llvm.blockaddress")]
    pub block_addr: Attribute<'static>,
    pub res: Type<'static>,
}
