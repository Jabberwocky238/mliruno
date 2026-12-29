use crate::mlir;
use crate::dialects::gpu::MappingId;

/// `scf.forall` 的一维映射到warp 组
#[mlir::attr(
    "gpu.warpgroup",
    format = "`<` $id `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GPUWarpgroupMapping {
    pub id: MappingId,
}
