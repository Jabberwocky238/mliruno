use super::*;

use mlircontext::Attr;

#[mlir::op(
    "tosa.variable_read",
    format = "$name attr-dict `:` type($output1)",
    traits(AnyTypeOf<Tosa_Tensor>(output1))
)]
pub struct VariableReadOp {
    #[attr(symbol)]
    pub name: Attr,
    pub output1: Ty,
}
