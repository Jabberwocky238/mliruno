#[cfg(feature = "target.spirv")]
mod to_spirv;
#[cfg(feature = "target.emitc")]
#[cfg(feature = "target.spirv")]
pub use to_spirv::FuncToSpirv;
#[cfg(feature = "target.emitc")]
