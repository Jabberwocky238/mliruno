use mlircontext::Ty;

use crate::mlir;

/// 带下标表的张量 DMA 基址
#[mlir::ty(
    "amdgpu.tdm_gather_base",
    format = "`<` $elementType `,` $indexType `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct TDMGatherBaseType {
    pub elementType: Ty,
    pub indexType: Ty,
}
