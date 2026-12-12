//! amdgpu 方言的 pass（MLIR `mlir/lib/Dialect/AMDGPU/Transforms`）

mod chipset;
mod emulate_atomics;
mod maskedload_to_load;
mod resolve_strided_metadata;

pub use chipset::Chipset;
pub use emulate_atomics::AmdgpuEmulateAtomics;
pub use maskedload_to_load::AmdgpuMaskedloadToLoad;
pub use resolve_strided_metadata::AmdgpuResolveStridedMetadata;
