use alloc::string::String;

use crate::mlir;

/// 源文件：`#llvm.di_file<"a.c" in "/tmp">`
#[mlir::attr(
    "llvm.di_file",
    format = "`<` $name `in` $directory `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct DIFile {
    pub name: String,
    pub directory: String,
}
