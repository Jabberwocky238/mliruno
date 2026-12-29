use super::*;

use mlircontext::Attr;

/// `ml_program.global_load_const @g : type`：读常量全局量
#[mlir::op(
    "ml_program.global_load_const",
    format = "$global `:` type($result) attr-dict",
    traits(Pure, SymbolRefAttr(global))
)]
pub struct GlobalLoadConstOp {
    pub global: Attr,
    pub result: Ty,
}
