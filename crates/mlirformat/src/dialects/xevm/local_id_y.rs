use super::*;

#[mlir::op(
    "xevm.local_id.y",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AnyTypeOf<(I32, I64)>(res))
)]
pub struct WorkitemIdYOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
