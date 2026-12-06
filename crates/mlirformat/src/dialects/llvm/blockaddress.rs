use super::*;

#[mlir::op(
    "llvm.blockaddress",
    format = "$block_addr attr-dict `:` qualified(type($res))",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike)
)]
pub struct BlockAddressOp {
    #[attr(dialect = "llvm.blockaddress")]
    pub block_addr: Attribute<'static>,
    pub res: Type<'static>,
}
