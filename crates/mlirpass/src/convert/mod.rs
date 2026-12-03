//! The conversions into spirv and emitc (upstream `mlir/lib/Conversion/*ToSPIRV`, `*ToEmitC`), the
//! spirv dialect's transforms, and what they share: SPIR-V's target environment and type converter
//! (upstream `Dialect/SPIRV/Transforms`), EmitC's type converter. The lowerings into llvm are
//! mlirllvm's.

#[cfg(feature = "target.emitc")]
mod emitc;
#[cfg(feature = "target.spirv")]
mod spirv;
pub(crate) mod from_operands;
mod passes;
mod patterns;

#[cfg(feature = "target.emitc")]
pub use emitc::*;
#[cfg(feature = "target.spirv")]
pub use spirv::*;
// Empty when no dialect lowered here is on.
#[allow(unused_imports)]
pub use passes::*;
#[allow(unused_imports)]
pub use patterns::*;
