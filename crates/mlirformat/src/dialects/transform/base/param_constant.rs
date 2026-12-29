use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.param.constant",
    format = "$value attr-dict `->` type($param)",
    traits(TransformOpInterface, TransformParamTypeInterface(param))
)]
pub struct ParamConstantOp {
    pub value: Attr,
    pub param: Ty,
}
