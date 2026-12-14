use super::*;

#[mlir::op(
    "xevm.group_count.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AnyTypeOf<(I32, I64)>(res))
)]
pub struct GridDimXOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
