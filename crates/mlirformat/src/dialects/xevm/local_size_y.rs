use super::*;

#[mlir::op(
    "xevm.local_size.y",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AnyTypeOf<(I32, I64)>(res))
)]
pub struct WorkgroupDimYOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
