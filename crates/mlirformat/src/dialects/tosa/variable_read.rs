use super::*;

use crate::SymbolName;

#[mlir::op(
    "tosa.variable_read",
    format = "$name attr-dict `:` type($output1)",
    traits(AnyTypeOf<Tosa_Tensor>(output1))
)]
pub struct VariableReadOp {
    pub name: SymbolName,
    pub output1: Ty,
}
