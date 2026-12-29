use alloc::string::String;

use mlircontext::Attr;

use crate::mlir;
use crate::dialects::llvm::AliasScopeDomain;

/// 别名分析的作用域
#[mlir::attr(
    "llvm.alias_scope",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct AliasScope {
    pub id: Attr,
    pub domain: AliasScopeDomain,
    pub description: Option<String>,
}
