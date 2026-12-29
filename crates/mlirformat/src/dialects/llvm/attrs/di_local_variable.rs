use alloc::string::String;

use mlircontext::Attr;

use crate::mlir;
use crate::dialects::llvm::{DIFile, DIFlags};

/// 局部变量
#[mlir::attr(
    "llvm.di_local_variable",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct DILocalVariable {
    pub scope: Attr,
    pub name: Option<String>,
    pub file: Option<DIFile>,
    #[param(default)]
    pub line: u32,
    #[param(default)]
    pub arg: u32,
    #[param(default)]
    pub alignInBits: u32,
    #[name = "type"]
    pub ty: Option<Attr>,
    #[param(default, word)]
    pub flags: DIFlags,
}
