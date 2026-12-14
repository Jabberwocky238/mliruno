use super::*;

#[mlir::op(
    "transform.debug.emit_param_as_remark",
    format = "$param (`,` $message^)? (`at` $anchor^)?attr-dict `:` type($param) (`,` type($anchor)^)?",
    traits(TransformOpInterface, NavigationTransformOpTrait, TransformParamTypeInterface(param), TransformHandleTypeInterface(anchor), StrAttr(message))
)]
pub struct EmitParamAsRemarkOp {
    pub param: ValueId,
    pub anchor: Option<ValueId>,
    pub message: Option<Attribute<'static>>,
}
