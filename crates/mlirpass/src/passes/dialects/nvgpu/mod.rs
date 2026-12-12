//! nvgpu 方言的 pass（MLIR `mlir/lib/Dialect/NVGPU/Transforms`）

mod optimize_shared_memory;

pub use optimize_shared_memory::NvgpuOptimizeSharedMemory;
