use super::*;

#[mlir::op(
    "transform.debug.emit_param_as_remark",
    format = "$param (`,` $message^)? (`at` $anchor^)?attr-dict `:` type($param) (`,` type($anchor)^)?",
    traits(NavigationTransformOpTrait)
)]
pub struct EmitParamAsRemarkOp {
    #[slot(param_ty)]
    pub param: ValueId,
    #[slot(anchor_ty)]
    pub anchor: Option<ValueId>,
    pub message: Option<Attribute<'static>>,
    pub param_ty: Type<'static>,
    pub anchor_ty: Option<Type<'static>>,
}
