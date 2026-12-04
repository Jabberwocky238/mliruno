#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// This Op commits all prior initiated but uncommitted cp.async.bulk
/// instructions into a cp.async.bulk-group.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cp-async-bulk-commit-group)
#[mlir::op("nvvm.cp.async.bulk.commit.group", format = "attr-dict")]
pub struct CpAsyncBulkCommitGroupOp<'a> {
}
