pub(crate) mod canonicalize;
mod to_scf;
mod transforms;
mod unroll;
pub use unroll::VectorUnroll;

pub use to_scf::{VectorToScfOptions};
pub use transforms::{pre_patterns as vector_pre_patterns, transfer_lowering_patterns as vector_transfer_lowering_patterns, transfer_read_to_load, transfer_write_to_store};
pub(crate) use transforms::{VectorBuild, elem, vshape};
#[cfg(feature = "dialect.math")]
pub(crate) use transforms::zeros;
pub use canonicalize::VectorCanon;

#[cfg(feature = "dialect.xegpu")]
mod to_xegpu;
#[cfg(feature = "dialect.xegpu")]
pub use to_xegpu::{PrepareVectorToMma, VectorToXegpu};

#[cfg(all(feature = "dialect.gpu", feature = "dialect.nvgpu"))]
mod to_gpu;
#[cfg(all(feature = "dialect.gpu", feature = "dialect.nvgpu"))]
pub use to_gpu::{convert_vector_to_mma, convert_vector_to_mma_sync, VectorToGpu};

mod fold_ext;
pub use fold_ext::FoldArithExtension;
