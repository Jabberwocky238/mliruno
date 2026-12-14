use super::*;

#[mlir::op(
    "xevm.local_id.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AnyTypeOf<(I32, I64)>(res))
)]
pub struct WorkitemIdXOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
