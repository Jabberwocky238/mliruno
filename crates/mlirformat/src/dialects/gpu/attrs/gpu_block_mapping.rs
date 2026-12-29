use crate::mlir;
use crate::dialects::gpu::MappingId;

/// `scf.forall` 的一维映射到工作组
#[mlir::attr(
    "gpu.block",
    format = "`<` $id `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GPUBlockMapping {
    pub id: MappingId,
}
