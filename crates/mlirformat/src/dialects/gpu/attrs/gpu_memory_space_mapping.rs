use crate::mlir;
use crate::dialects::gpu::AddressSpace;

/// 映射到内存空间
#[mlir::attr(
    "gpu.memory_space",
    format = "$address_space"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GPUMemorySpaceMapping {
    pub address_space: AddressSpace,
}
