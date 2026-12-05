#[cfg(feature = "target.spirv")]
mod convert_memref_to_spirv;
#[cfg(feature = "target.spirv")]
#[cfg(feature = "target.emitc")]
mod convert_memref_to_emitc;
#[cfg(feature = "target.spirv")]
pub use convert_memref_to_spirv::*;
#[cfg(feature = "target.spirv")]
#[cfg(feature = "target.emitc")]
pub use convert_memref_to_emitc::*;
