use mlircontext::Ty;

use crate::mlir;

/// wgmma 的矩阵描述符
#[mlir::ty(
    "nvgpu.warpgroup.descriptor",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WarpgroupMatrixDescriptorType {
    pub tensor: Ty,
}
