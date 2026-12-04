#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.stacksave", format = "attr-dict `:` qualified(type($res))", results(res))]
pub struct StackSaveOp<'a> {
    pub res: Type<'a>,
}
