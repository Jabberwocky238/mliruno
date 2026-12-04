#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.experimental.noalias.scope.decl", format = "$scope attr-dict")]
pub struct NoAliasScopeDeclOp<'a> {
    #[attr(dialect = "llvm.alias_scope")]
    pub scope: Attribute<'a>,
}
