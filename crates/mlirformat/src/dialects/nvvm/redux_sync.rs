use super::*;

/// Redux Sync Op
#[mlir::op(
    "nvvm.redux.sync",
    format = "$kind $val `,` $mask_and_clamp attr-dict `:` type($val) `->` type($res)",
    traits(BoolAttr(abs, nan), AnyTypeOf<(I32, F32)>(val), I32(mask_and_clamp), AnyTypeOf<(I32, F32)>(res), AllTypesMatch(res, val), Redux(kind, abs, nan, res))
)]
pub struct ReduxOp {
    pub val: ValueId,
    #[attr(dialect = "nvvm<reduction_kind")]
    pub kind: Attribute<'static>,
    #[dtype(is = i32)]
    pub mask_and_clamp: ValueId,
    #[attr(default = "false")]
    pub abs: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub nan: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
