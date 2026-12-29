use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.dlti.query",
    format = "$keys `at` $target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformParamTypeInterface(associated_attr), ArrayAttr(keys))
)]
pub struct QueryOp {
    pub target: ValueId,
    pub keys: Attr,
    pub associated_attr: Ty,
}
