#[cfg(feature = "target.spirv")]
mod convert_vector_to_spirv;
#[cfg(feature = "target.spirv")]
pub use convert_vector_to_spirv::*;
