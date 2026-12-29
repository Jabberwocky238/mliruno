use crate::mlir;
use crate::dialects::xevm::TruncfDstElemTypes;

/// 转换后的元素类型
#[mlir::attr(
    "xevm.dst_etype",
    format = "`dst_etype` `=` $etype"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct TruncfDstElemType {
    pub etype: TruncfDstElemTypes,
}
