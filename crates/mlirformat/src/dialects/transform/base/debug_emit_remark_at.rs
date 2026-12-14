use super::*;

#[mlir::op(
    "transform.debug.emit_remark_at",
    format = "$at `,` $message attr-dict `:` type($at)",
    traits(NavigationTransformOpTrait, AnyTypeOf<Transform_AnyHandleType>(at), EmitRemarkAtAttrs(message))
)]
pub struct EmitRemarkAtOp {
    pub at: ValueId,
    pub message: Attribute<'static>,
}
