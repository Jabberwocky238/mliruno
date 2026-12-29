use mlircontext::Attr;

use crate::mlir;

/// 选项的值取第 `index` 个动态选项
#[mlir::attr(
    "transform.param_operand",
    format = "`<` `index` `=` $index `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ParamOperand {
    /// `i64` 整数
    pub index: Attr,
}
