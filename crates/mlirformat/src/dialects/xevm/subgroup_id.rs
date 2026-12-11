use super::*;

#[mlir::op(
    "xevm.subgroup_id",
    format = "(`range` $range^)? attr-dict `:` type($res)"
)]
pub struct SubgroupIdOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
