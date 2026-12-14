use super::*;

#[mlir::op(
    "xevm.group_count.z",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AnyTypeOf<(I32, I64)>(res))
)]
pub struct GridDimZOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
