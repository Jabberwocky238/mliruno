#[cfg(all(feature = "target.spirv", feature = "dialect.memref", feature = "dialect.func"))]
mod to_spirv;
#[cfg(all(feature = "target.spirv", feature = "dialect.memref", feature = "dialect.func"))]
pub use to_spirv::TensorToSpirv;
