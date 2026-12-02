//! 最终产出：目标代码与产物。
//!
//! What mlirpass compiles to — EmitC, SPIR-V binaries, GLSL source, x86-64 and AArch64 machine
//! code — and the lowerings into them, on top of mlirpass and mlirllvm. Its passes register with
//! [`add_passes`]; [`passes`] is every pass of the three crates.

#![no_std]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

// What the code here and the macros' `crate::` paths name: mlirpass's IR, rewriting and passes,
// and mlirllvm's LLVM type converter.
#[allow(unused_imports)]
use mlirllvm::*;
#[allow(unused_imports)]
use mlirpass::*;

mod passes;
mod patterns;
#[path = "registry.gen.rs"]
mod registry;
mod targets;
#[cfg(feature = "target.gpu")]
pub mod dialects;
#[cfg(feature = "target.gpu")]
pub mod binary;

pub use ::mlirllvm;
pub use ::mlirpass;
// Empty when no dialect the crate lowers is on.
#[allow(unused_imports)]
pub use passes::*;
#[allow(unused_imports)]
pub use patterns::*;
pub use registry::{add_passes, passes};
pub use targets::*;

/// The extension traits the lowerings here call on mlirpass's rewriters, and mlirllvm's.
pub mod prelude {
    pub use mlirllvm::prelude::*;
    #[cfg(all(feature = "dialect.arith", feature = "target.spirv"))]
    pub use crate::ArithSpirvBuild;
    #[cfg(all(feature = "dialect.memref", feature = "target.spirv"))]
    pub use crate::MemrefSpirvBuild;
    #[cfg(feature = "target.emitc")]
    pub use crate::EmitcBuild;
    #[cfg(feature = "target.spirv")]
    pub use crate::SpirvBuild;
}
