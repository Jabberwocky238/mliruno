#[cfg(feature = "target.spirv")]
mod convert_func_to_spirv;
#[cfg(feature = "target.emitc")]
#[cfg(feature = "target.spirv")]
pub use convert_func_to_spirv::*;
#[cfg(feature = "target.emitc")]
