#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.debugtrap", format = "attr-dict")]
pub struct DebugTrap<'a> {
}
