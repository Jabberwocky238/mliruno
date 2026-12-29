use crate::mlir;
use crate::dialects::xevm::ExtfDstElemTypes;

/// 转换后的元素类型
#[mlir::attr(
    "xevm.ext_dst_etype",
    format = "`dst_etype` `=` $etype"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct ExtfDstElemType {
    pub etype: ExtfDstElemTypes,
}
