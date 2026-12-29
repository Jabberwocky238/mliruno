use alloc::string::String;

use mlircontext::Attr;

use crate::mlir;
use crate::dialects::llvm::DIFile;

/// 标号
#[mlir::attr(
    "llvm.di_label",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct DILabel {
    pub scope: Attr,
    pub name: Option<String>,
    pub file: Option<DIFile>,
    #[param(default)]
    pub line: u32,
}
