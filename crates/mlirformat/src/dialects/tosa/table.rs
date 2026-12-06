use super::*;

#[mlir::op(
    "tosa.table",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(TosaResolvableShapeOperands)
)]
pub struct TableOp {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(table_ty)]
    pub table: ValueId,
    pub input1_ty: Type<'static>,
    pub table_ty: Type<'static>,
    pub output: Type<'static>,
}
