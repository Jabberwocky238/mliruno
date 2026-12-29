use mlircontext::Ty;

use crate::mlir;

/// 张量 DMA 的基址
#[mlir::ty(
    "amdgpu.tdm_base",
    format = "`<` $elementType `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct TDMBaseType {
    pub elementType: Ty,
}
