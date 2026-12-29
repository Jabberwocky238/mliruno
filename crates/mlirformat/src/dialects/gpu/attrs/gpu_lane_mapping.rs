use crate::mlir;
use crate::dialects::gpu::MappingId;

/// `scf.forall` 的一维映射到lane
#[mlir::attr(
    "gpu.lane",
    format = "`<` $id `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GPULaneMapping {
    pub id: MappingId,
}
