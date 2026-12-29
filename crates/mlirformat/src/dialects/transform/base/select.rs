use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.select",
    format = "$op_name `in` $target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformHandleTypeInterface(result), StrAttr(op_name))
)]
pub struct SelectOp {
    pub target: ValueId,
    pub op_name: Attr,
    pub result: Ty,
}
