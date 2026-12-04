#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.trap", format = "attr-dict")]
pub struct Trap<'a> {
}
