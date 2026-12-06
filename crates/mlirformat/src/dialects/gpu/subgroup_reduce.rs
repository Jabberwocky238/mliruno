use super::*;

#[mlir::op(
    "gpu.subgroup_reduce",
    format = "` ` (`` $op^)? $value (`uniform` $uniform^)? (`cluster` `(` `size` `=` $cluster_size^ (`,` `stride` `=` $cluster_stride^)? `)`)? attr-dict `:` functional-type($value, $result)",
    results(result),
    traits(NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct SubgroupReduceOp {
    #[slot(result)]
    pub value: ValueId,
    #[attr(dialect = "gpu<all_reduce_op")]
    pub op: Attribute<'static>,
    pub uniform: bool,
    #[attr(int = "i32")]
    pub cluster_size: Option<Attribute<'static>>,
    #[attr(int = "i32", default = "1")]
    pub cluster_stride: Option<Attribute<'static>>,
    pub result: Type<'static>,
}
