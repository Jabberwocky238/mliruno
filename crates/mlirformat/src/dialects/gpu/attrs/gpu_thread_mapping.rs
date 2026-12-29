use crate::mlir;
use crate::dialects::gpu::MappingId;

/// `scf.forall` 的一维映射到线程
#[mlir::attr(
    "gpu.thread",
    format = "`<` $id `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GPUThreadMapping {
    pub id: MappingId,
}
