#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.stackrestore", format = "$ptr attr-dict `:` qualified(type($ptr))")]
pub struct StackRestoreOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    pub ptr_ty: Type<'a>,
}
