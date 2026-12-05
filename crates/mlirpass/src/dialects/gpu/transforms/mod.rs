//! gpu's own passes (upstream `Dialect/GPU/Transforms`), one file each with its patterns

#[cfg(all(feature = "dialect.memref", feature = "dialect.affine"))]
mod decompose_memrefs;

#[cfg(all(feature = "dialect.memref", feature = "dialect.affine"))]
pub use decompose_memrefs::GpuDecomposeMemrefs;

#[cfg(feature = "dialect.memref")]
mod launch_sink_index_computations;

#[cfg(feature = "dialect.memref")]
pub use launch_sink_index_computations::GpuLaunchSinkIndexComputations;

#[cfg(feature = "dialect.arith")]
mod kernel_outlining;

#[cfg(feature = "dialect.arith")]
pub use kernel_outlining::GpuKernelOutlining;

mod attach_target;

pub use attach_target::{NvvmAttachTarget, SpirvAttachTarget, XevmAttachTarget};

#[cfg(all(feature = "dialect.memref", feature = "dialect.scf", feature = "dialect.vector"))]
mod eliminate_barriers;

#[cfg(all(feature = "dialect.memref", feature = "dialect.scf", feature = "dialect.vector"))]
pub use eliminate_barriers::GpuEliminateBarriers;
