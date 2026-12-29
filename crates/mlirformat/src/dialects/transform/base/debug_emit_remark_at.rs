use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.debug.emit_remark_at",
    format = "$at `,` $message attr-dict `:` type($at)",
    traits(TransformOpInterface, AnyTypeOf<Transform_AnyHandleType>(at), StrAttr(message))
)]
pub struct EmitRemarkAtOp {
    pub at: ValueId,
    pub message: Attr,
}
