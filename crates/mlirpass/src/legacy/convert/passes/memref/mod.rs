#[cfg(feature = "target.spirv")]
mod convert_memref_to_spirv;
#[cfg(feature = "target.spirv")]
mod map_memref_spirv_storage_class;
#[cfg(feature = "target.emitc")]
mod convert_memref_to_emitc;
#[cfg(feature = "target.spirv")]
pub use convert_memref_to_spirv::*;
#[cfg(feature = "target.spirv")]
pub use map_memref_spirv_storage_class::*;
#[cfg(feature = "target.emitc")]
pub use convert_memref_to_emitc::*;
