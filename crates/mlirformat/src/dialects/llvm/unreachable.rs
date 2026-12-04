#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.unreachable", format = "attr-dict", traits(IsTerminator))]
pub struct UnreachableOp<'a> {
}
