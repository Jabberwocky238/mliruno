use super::*;

#[mlir::op(
    "xevm.group_id.z",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AnyTypeOf<(I32, I64)>(res))
)]
pub struct WorkgroupIdZOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
