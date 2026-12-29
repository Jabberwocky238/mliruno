use super::*;

use mlircontext::Attr;

#[mlir::op(
    "tosa.variable_write",
    format = "$name attr-dict `,` $input1 `:` type($input1)",
    traits(AnyTypeOf<Tosa_Tensor>(input1))
)]
pub struct VariableWriteOp {
    #[attr(symbol)]
    pub name: Attr,
    pub input1: ValueId,
}
