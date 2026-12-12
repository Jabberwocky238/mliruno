//! gpu 方言的 pass（MLIR `mlir/lib/Dialect/GPU/Transforms`）

mod attach_target;

pub use attach_target::{AttachTarget, TargetKind};
