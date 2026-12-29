use crate::mlir;
use crate::dialects::gpu::MappingId;

/// `scf.forall` 的一维映射到warp
#[mlir::attr(
    "gpu.warp",
    format = "`<` $id `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GPUWarpMapping {
    pub id: MappingId,
}
