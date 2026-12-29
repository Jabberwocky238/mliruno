use crate::mlir;
use crate::dialects::xevm::ExtfSrcElemTypes;

/// 转换前的元素类型
#[mlir::attr(
    "xevm.ext_src_etype",
    format = "`src_etype` `=` $etype"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct ExtfSrcElemType {
    pub etype: ExtfSrcElemTypes,
}
