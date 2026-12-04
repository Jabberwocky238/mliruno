#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.intr.vaend`: Destroys `arg_list`, which has been initialized by `intr.vastart` or `intr.vacopy`.
#[mlir::op("llvm.intr.vaend", format = "$arg_list attr-dict `:` qualified(type($arg_list))")]
pub struct VaEndOp<'a> {
    #[slot(arg_list_ty)]
    pub arg_list: ValueId,
    pub arg_list_ty: Type<'a>,
}
