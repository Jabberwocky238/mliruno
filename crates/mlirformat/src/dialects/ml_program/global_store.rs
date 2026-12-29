use super::*;

use mlircontext::Attr;

/// `ml_program.global_store @g = %v : type`：写可变全局量
#[mlir::op(
    "ml_program.global_store",
    format = "$global `=` $value `:` type($value) attr-dict",
    traits(WritesAny)
)]
pub struct GlobalStoreOp {
    pub global: Attr,
    pub value: ValueId,
}
