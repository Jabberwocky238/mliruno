use alloc::string::String;

use mlircontext::Attr;

use crate::mlir;

/// 别名分析作用域所属的域
#[mlir::attr(
    "llvm.alias_scope_domain",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct AliasScopeDomain {
    pub id: Attr,
    pub description: Option<String>,
}
