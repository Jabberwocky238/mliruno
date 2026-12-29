use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.debug.emit_param_as_remark",
    format = "$param (`,` $message^)? (`at` $anchor^)?attr-dict `:` type($param) (`,` type($anchor)^)?",
    traits(TransformOpInterface, TransformParamTypeInterface(param), TransformHandleTypeInterface(anchor), StrAttr(message))
)]
pub struct EmitParamAsRemarkOp {
    pub param: ValueId,
    pub anchor: Option<ValueId>,
    pub message: Option<Attr>,
}
