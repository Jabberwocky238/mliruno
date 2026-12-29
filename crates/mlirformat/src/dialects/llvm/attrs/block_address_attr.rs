use mlircontext::Attr;

use crate::mlir;
use crate::dialects::llvm::BlockTagAttr;

/// 块的地址：函数与其中的块标签
#[mlir::attr(
    "llvm.blockaddress",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct BlockAddressAttr {
    pub function: Attr,
    pub tag: BlockTagAttr,
}
