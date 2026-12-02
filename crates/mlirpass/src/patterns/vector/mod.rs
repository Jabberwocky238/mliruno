mod canonicalize;
mod to_scf;
mod transforms;

pub use to_scf::{VectorToScfOptions};
pub use transforms::{pre_patterns as vector_pre_patterns, transfer_read_to_load, transfer_write_to_store};
pub(crate) use transforms::{VectorBuild, elem, vshape};
#[cfg(feature = "dialect.math")]
pub(crate) use transforms::zeros;
pub use canonicalize::VectorCanon;
pub(crate) use canonicalize::Folder as VectorFolder;

#[cfg(feature = "dialect.xegpu")]
mod to_xegpu;
#[cfg(feature = "dialect.xegpu")]
pub use to_xegpu::{PrepareVectorToMma, VectorToXegpu};
