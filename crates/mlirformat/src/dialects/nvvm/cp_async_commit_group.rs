#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("nvvm.cp.async.commit.group", format = "attr-dict")]
pub struct CpAsyncCommitGroupOp<'a> {
}
