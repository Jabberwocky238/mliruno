#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.intr.dbg.declare`: Describes how the address relates to a source language variable.
#[mlir::op("llvm.intr.dbg.declare", format = "qualified($varInfo) (qualified($locationExpr)^)? `=` $addr `:` qualified(type($addr)) attr-dict")]
pub struct DbgDeclareOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[attr(name = "varInfo", dialect = "llvm.di_local_variable")]
    pub var_info: Attribute<'a>,
    #[attr(name = "locationExpr", dialect = "llvm.di_expression")]
    pub location_expr: Option<Attribute<'a>>,
    pub addr_ty: Type<'a>,
}
