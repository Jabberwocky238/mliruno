use mlircontext::Ty;

use crate::mlir;

/// wgmma 的累加器
#[mlir::ty(
    "nvgpu.warpgroup.accumulator",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WarpgroupAccumulatorType {
    pub fragmented: Ty,
}
