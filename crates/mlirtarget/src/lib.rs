//! 最终产出：目标代码与产物。
//!
//! What the compiler emits at the end, one way: GLSL source from SPIR-V, x86-64 / AArch64 / i686 /
//! MIPS / RV32 machine code and a JIT's stencils, GPU machine code and images. The lowerings into
//! spirv and emitc are mlirpass's, into llvm mlirllvm's. [`passes`] is every pass of the three
//! crates.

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

#[path = "registry.gen.rs"]
mod registry;
mod targets;
#[cfg(feature = "target.gpu")]
pub mod dialects;
#[cfg(feature = "target.gpu")]
pub mod binary;

pub use ::mlirllvm;
pub use ::mlirpass;
pub use registry::{add_passes, passes};
pub use targets::*;

/// The extension traits mlirpass's and mlirllvm's lowerings call on the rewriters.
pub mod prelude {
    pub use mlirllvm::prelude::*;
}
