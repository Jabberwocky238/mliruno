#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Fence operation that applies on the prior nvvm.mbarrier.init
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-membar)
#[mlir::op("nvvm.fence.mbarrier.init", format = "attr-dict")]
pub struct FenceMbarrierInitOp<'a> {
}
