use super::*;

use crate::SymbolName;

#[mlir::op(
    "tosa.variable_write",
    format = "$name attr-dict `,` $input1 `:` type($input1)",
    traits(AnyTypeOf<Tosa_Tensor>(input1))
)]
pub struct VariableWriteOp {
    pub name: SymbolName,
    pub input1: ValueId,
}
