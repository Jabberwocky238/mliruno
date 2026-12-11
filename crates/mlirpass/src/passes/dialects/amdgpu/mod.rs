//! amdgpu 方言的 pass（MLIR `mlir/lib/Dialect/AMDGPU/Transforms`）

mod chipset;
mod emulate_atomics;

pub use chipset::Chipset;
pub use emulate_atomics::AmdgpuEmulateAtomics;
