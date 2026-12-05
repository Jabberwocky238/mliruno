//! gpu's own passes (upstream `Dialect/GPU/Transforms`), one file each with its patterns

#[cfg(all(feature = "dialect.memref", feature = "dialect.affine"))]
mod decompose_memrefs;

#[cfg(all(feature = "dialect.memref", feature = "dialect.affine"))]
pub use decompose_memrefs::GpuDecomposeMemrefs;
