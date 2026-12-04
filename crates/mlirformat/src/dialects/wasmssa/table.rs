#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.table`: WebAssembly table value
#[mlir::op("wasmssa.table", format = "(`exported` $exported^)? $sym_name $type attr-dict", ods("sym_name" = C::Str, "exported" = C::Unit))]
pub struct TableOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub exported: bool,
}
