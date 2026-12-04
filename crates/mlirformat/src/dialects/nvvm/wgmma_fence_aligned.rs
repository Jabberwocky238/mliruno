#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Enforce an ordering of register accesses between warpgroup level matrix
/// multiplication and other operations.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#asynchronous-warpgroup-level-matrix-instructions-wgmma-fence)
#[mlir::op("nvvm.wgmma.fence.aligned", format = "attr-dict", traits(NVVMRequiresSM = [903]))]
pub struct WgmmaFenceAlignedOp<'a> {
}
