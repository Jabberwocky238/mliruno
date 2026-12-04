pub(crate) mod canonicalize;

pub use canonicalize::ArithCanon;
pub(crate) use canonicalize::Folder as ArithFolder;
#[cfg(feature = "dialect.math")]
pub(crate) use canonicalize::float_layout;

#[cfg(all(feature = "dialect.amdgpu", feature = "dialect.vector"))]
mod to_amdgpu;
#[cfg(all(feature = "dialect.amdgpu", feature = "dialect.vector"))]
pub use to_amdgpu::ArithToAmdgpu;
