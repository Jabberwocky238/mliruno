#[cfg(feature = "target.spirv")]
mod glsl;

#[cfg(feature = "target.spirv")]
pub use glsl::*;
