use mlircontext::Attr;

use crate::mlir;

/// 访存组，循环标注的 `parallelAccesses` 引用它
#[mlir::attr(
    "llvm.access_group",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct AccessGroup {
    pub id: Attr,
}
