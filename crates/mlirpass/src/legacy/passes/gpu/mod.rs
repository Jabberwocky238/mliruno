mod gpu_eliminate_barriers;
mod gpu_kernel_outlining;
mod gpu_launch_sink_index_computations;
mod outlining;

pub use gpu_eliminate_barriers::GpuEliminateBarriers;
pub use gpu_kernel_outlining::{GpuKernelOutlining};
pub use gpu_launch_sink_index_computations::{GpuLaunchSinkIndexComputations};

mod nvvm_attach_target;
mod xevm_attach_target;
pub use nvvm_attach_target::NvvmAttachTarget;
pub use xevm_attach_target::XevmAttachTarget;


#[cfg(all(feature = "dialect.memref", feature = "dialect.affine"))]
mod gpu_decompose_memrefs;
#[cfg(all(feature = "dialect.memref", feature = "dialect.affine"))]
pub use gpu_decompose_memrefs::GpuDecomposeMemrefsPass;
