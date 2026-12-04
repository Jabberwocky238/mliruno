#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Commits all prior uncommitted warpgroup level matrix multiplication operations.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#asynchronous-warpgroup-level-matrix-instructions-wgmma-commit-group)
#[mlir::op("nvvm.wgmma.commit.group.sync.aligned", format = "attr-dict", traits(NVVMRequiresSM = [903]))]
pub struct WgmmaGroupSyncAlignedOp<'a> {
}
