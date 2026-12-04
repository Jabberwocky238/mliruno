#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.return`: Return from the current function frame
#[mlir::op("wasmssa.return", format = "attr-dict ($operands^ `:` type($operands))?", traits(IsTerminator))]
pub struct ReturnOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}
