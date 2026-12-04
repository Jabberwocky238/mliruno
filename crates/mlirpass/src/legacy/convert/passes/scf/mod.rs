#[cfg(all(feature = "target.spirv", feature = "dialect.arith", feature = "dialect.func", feature = "dialect.index", feature = "dialect.memref"))]
mod convert_scf_to_spirv;
#[cfg(feature = "target.emitc")]
mod convert_scf_to_emitc;
#[cfg(all(feature = "target.spirv", feature = "dialect.arith", feature = "dialect.func", feature = "dialect.index", feature = "dialect.memref"))]
pub use convert_scf_to_spirv::*;
#[cfg(feature = "target.emitc")]
pub use convert_scf_to_emitc::*;
