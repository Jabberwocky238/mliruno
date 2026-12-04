#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.exit`: Exit Op
///
/// Ends execution of a thread.
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#control-flow-instructions-exit)
#[mlir::op("nvvm.exit", format = "attr-dict")]
pub struct Exit<'a> {
}
