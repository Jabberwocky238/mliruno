#[cfg(all(feature = "dialect.gpu", feature = "dialect.affine"))]
mod convert_parallel_loops_to_gpu;
mod convert_scf_to_cf;
#[cfg(all(feature = "dialect.gpu", feature = "dialect.affine"))]
mod gpu_map_parallel_loops;

#[cfg(all(feature = "dialect.gpu", feature = "dialect.affine"))]
pub use convert_parallel_loops_to_gpu::{ConvertParallelLoopsToGpu};
#[cfg(all(feature = "dialect.gpu", feature = "dialect.affine"))]
pub use gpu_map_parallel_loops::{GpuMapParallelLoops};
pub use convert_scf_to_cf::ConvertScfToCf;

#[cfg(feature = "dialect.affine")]
mod parallel_loop_collapsing;
#[cfg(feature = "dialect.affine")]
pub use parallel_loop_collapsing::TestScfParallelLoopCollapsing;
