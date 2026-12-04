#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.intr.vastart`: Initializes `arg_list` for subsequent variadic argument extractions.
#[mlir::op("llvm.intr.vastart", format = "$arg_list attr-dict `:` qualified(type($arg_list))")]
pub struct VaStartOp<'a> {
    #[slot(arg_list_ty)]
    pub arg_list: ValueId,
    pub arg_list_ty: Type<'a>,
}
