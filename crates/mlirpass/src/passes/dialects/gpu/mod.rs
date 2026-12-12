//! gpu 方言的 pass（MLIR `mlir/lib/Dialect/GPU/Transforms`）

mod attach_target;
mod map_parallel_loops;

pub use attach_target::{AttachTarget, TargetKind};
pub use map_parallel_loops::{GpuMapParallelLoops, MappingPolicy};
