//! 导出：把 mlirformat 的 IR 写成字节和文本。
//!
//! MLIR exported, one way: an llvm-dialect module as LLVM IR text (`LlvmIrFormat`, as
//! `mlir-translate --mlir-to-llvmir`), a `spirv.module` as a SPIR-V binary (`SpirvWriter`, as
//! `mlir-translate --serialize-spirv`) and as GLSL source (`SpirvGlsl`), and GPU machine code and
//! images. No pass runs here: what needs lowering first is lowered by the caller (mlirpass).
//! Turning `.ll` into machine code is mlirllvm's.

#![no_std]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

mod format;
mod plugin;
mod targets;
#[cfg(feature = "target.gpu")]
pub mod dialects;
#[cfg(feature = "target.gpu")]
pub mod binary;

pub use format::{Pool, Write, Writers};
pub use plugin::{Plugin, Registry};
pub use targets::*;
