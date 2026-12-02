#[cfg(all(feature = "target.spirv", feature = "dialect.memref", feature = "dialect.func"))]
mod convert_tensor_to_spirv;
#[cfg(all(feature = "target.spirv", feature = "dialect.memref", feature = "dialect.func"))]
pub use convert_tensor_to_spirv::*;
