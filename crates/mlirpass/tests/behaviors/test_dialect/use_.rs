use mlircontext::ValueId;
use mlirformat::mlir;

/// 普通的使用者（不是终结符）
#[mlir::op(
    "test.use",
    format = "$value attr-dict `:` type($value)"
)]
pub struct Use {
    pub value: ValueId,
}
