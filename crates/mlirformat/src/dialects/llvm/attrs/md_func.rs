use mlircontext::Attr;

use crate::mlir;

/// 当元数据用的函数（或全局）符号：`#llvm.md_func<@my_kernel>`
#[mlir::attr(
    "llvm.md_func",
    format = "`<` $name `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MDFunc {
    /// 符号引用
    pub name: Attr,
}
