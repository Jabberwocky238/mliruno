#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.breakpoint`: Breakpoint Op
///
/// Breakpoint suspends execution of the program for debugging.
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#miscellaneous-instructions-brkpt)
#[mlir::op("nvvm.breakpoint", format = "attr-dict")]
pub struct Breakpoint<'a> {
}
