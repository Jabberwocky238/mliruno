use crate::mlir;

/// 块标签的编号
#[mlir::attr(
    "llvm.blocktag",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct BlockTagAttr {
    pub id: u32,
}
