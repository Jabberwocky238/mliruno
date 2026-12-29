use crate::mlir;

/// `scf.forall` 的映射只用掩码里的那些处理单元
#[mlir::attr(
    "gpu.mask",
    format = "`<` $mask `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GPUMappingMask {
    pub mask: i64,
}
