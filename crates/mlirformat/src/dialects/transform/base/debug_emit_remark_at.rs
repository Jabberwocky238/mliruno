use super::*;

#[mlir::op(
    "transform.debug.emit_remark_at",
    format = "$at `,` $message attr-dict `:` type($at)",
    traits(NavigationTransformOpTrait)
)]
pub struct EmitRemarkAtOp {
    #[slot(at_ty)]
    pub at: ValueId,
    pub message: Attribute<'static>,
    pub at_ty: Type<'static>,
}
