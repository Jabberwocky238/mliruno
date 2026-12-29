use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.get_producer_of_operand",
    format = "$target `[` $operand_number `]` attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformHandleTypeInterface(producer), I64Attr(operand_number))
)]
pub struct GetProducerOfOperand {
    pub target: ValueId,
    #[attr(int = "i64")]
    pub operand_number: Attr,
    pub producer: Ty,
}
