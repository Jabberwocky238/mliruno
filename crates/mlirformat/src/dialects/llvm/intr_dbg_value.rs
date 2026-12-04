#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.intr.dbg.value`: Describes how the value relates to a source language variable.
#[mlir::op("llvm.intr.dbg.value", format = "qualified($varInfo) (qualified($locationExpr)^)? `=` $value `:` qualified(type($value)) attr-dict")]
pub struct DbgValueOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr(name = "varInfo", dialect = "llvm.di_local_variable")]
    pub var_info: Attribute<'a>,
    #[attr(name = "locationExpr", dialect = "llvm.di_expression")]
    pub location_expr: Option<Attribute<'a>>,
    pub value_ty: Type<'a>,
}
