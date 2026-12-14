use super::*;

#[mlir::op(
    "xevm.local_size.z",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AnyTypeOf<(I32, I64)>(res))
)]
pub struct WorkgroupDimZOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
