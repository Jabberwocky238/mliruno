use super::*;

use mlircontext::Attr;

/// `ml_program.global_load @g : type`：读可变全局量（有副作用）
#[mlir::op(
    "ml_program.global_load",
    format = "$global `:` type($result) attr-dict",
    traits(ReadsAny)
)]
pub struct GlobalLoadOp {
    pub global: Attr,
    pub result: Ty,
}
