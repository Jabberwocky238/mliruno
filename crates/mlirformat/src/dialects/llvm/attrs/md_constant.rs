use mlircontext::Attr;

use crate::mlir;

/// 当元数据用的常量：`#llvm.md_const<42 : i32>`
#[mlir::attr(
    "llvm.md_const",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MDConstant {
    pub value: Attr,
}
