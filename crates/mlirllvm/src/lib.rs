//! LLVM in Rust: LLVM IR ([`ir`], read from and written as `.ll`), its intrinsics
//! ([`intrinsics`]), and CPU machine code from it ([`codegen`]: upstream LLVM's `CodeGen` and
//! `Target/*`).
//!
//! Being ported off MLIR (SPEC 3A): `src/passes`, `src/patterns`, `src/targets`, `transform.rs`
//! and `registry.gen.rs` are the lowerings into the llvm dialect that move to mlirpass's
//! `conversion/`, no longer built here; `codegen/prep.rs`, `simplify.rs` and `tre.rs` (the
//! llvm dialect's `-O1`..`-O3` clean-up) are not built either, until `opt/` takes their place.

#![no_std]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

pub mod codegen;
pub mod intrinsics;
pub mod ir;
mod object;

pub use object::{Arch, Compiled, Format, Target, compile, write};
