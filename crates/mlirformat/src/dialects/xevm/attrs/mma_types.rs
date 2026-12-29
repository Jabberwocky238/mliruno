use crate::mlir;
use crate::dialects::xevm::ElemType;

/// 矩阵乘各操作数的元素类型
#[mlir::attr(
    "xevm.mma_types",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct MMATypes {
    pub d: ElemType,
    pub a: ElemType,
    pub b: ElemType,
    pub c: Option<ElemType>,
}
