use mlircontext::ValueId;

use crate::mlir;

#[mlir::op(
    "t.ret",
    format = "attr-dict ($operands^ `:` type($operands))?"
)]
pub struct Ret {
    pub operands: Vec<ValueId>,
}
