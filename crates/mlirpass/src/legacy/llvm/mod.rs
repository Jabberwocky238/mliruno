//! The lowerings into the llvm dialect (and nvvm, rocdl, xevm): the LLVM type converter,
//! `convert-to-llvm` and the `convert-*-to-llvm` passes, upstream's `Conversion/*ToLLVM`.
//!
//! Moved in from mlirllvm, whose entry is LLVM IR now (SPEC phase 3A); the phase-2 restructuring
//! spreads them over `conversion/`.

mod passes;
mod patterns;
#[path = "registry.gen.rs"]
mod registry;
mod targets;
mod transform;

// Empty when no dialect lowered here is on.
#[allow(unused_imports)]
pub use passes::*;
#[allow(unused_imports)]
pub use patterns::*;
pub(crate) use registry::add_passes;
pub use targets::*;
pub(crate) use transform::implement;
