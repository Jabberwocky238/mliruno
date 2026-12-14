use super::*;

#[mlir::op(
    "xevm.subgroup_size",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AnyTypeOf<(I32, I64)>(res))
)]
pub struct SubgroupSizeOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
