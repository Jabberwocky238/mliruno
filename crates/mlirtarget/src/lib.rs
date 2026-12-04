//! 最终产出：目标代码与产物。
//!
//! What the compiler emits at the end, one way: GLSL source from SPIR-V, x86-64 / AArch64 / i686 /
//! MIPS / RV32 machine code and a JIT's stencils, their object files (ELF, Mach-O, COFF), GPU
//! machine code and images. The lowerings into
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
pub mod plugin;
mod targets;
#[cfg(any(feature = "target.x86_64", feature = "target.aarch64", feature = "target.x86", feature = "target.mips32", feature = "target.mips64", feature = "target.riscv32"))]
pub mod object;
#[cfg(feature = "target.gpu")]
pub mod dialects;
#[cfg(feature = "target.gpu")]
pub mod binary;

pub use plugin::{Backend, Backends, Host, Plugin, Registry};
pub use registry::{add_passes, passes};
pub use targets::*;

/// The interfaces of the crates below this one
pub fn interfaces<'i>() -> Interfaces<'i> {
    mlirllvm::interfaces()
}

