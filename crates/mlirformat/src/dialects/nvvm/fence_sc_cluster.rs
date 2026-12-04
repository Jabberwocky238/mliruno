#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("nvvm.fence.sc.cluster", format = "attr-dict")]
pub struct FenceScClusterOp<'a> {
}
