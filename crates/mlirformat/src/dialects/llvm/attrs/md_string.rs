use mlircontext::Attr;

use crate::mlir;

/// 元数据字符串：`#llvm.md_string<"foo.buffer">`
#[mlir::attr(
    "llvm.md_string",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MDString {
    /// 字符串属性
    pub value: Attr,
}
