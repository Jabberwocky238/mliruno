#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.intr.dbg.label`: Relates the program to a debug information label.
#[mlir::op("llvm.intr.dbg.label", format = "$label attr-dict")]
pub struct DbgLabelOp<'a> {
    #[attr(dialect = "llvm.di_label")]
    pub label: Attribute<'a>,
}
