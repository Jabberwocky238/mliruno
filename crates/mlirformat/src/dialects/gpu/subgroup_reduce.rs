use super::*;

use mlircontext::Attr;

#[mlir::op(
    "gpu.subgroup_reduce",
    format = "` ` (`` $op^)? $value (`uniform` $uniform^)? (`cluster` `(` `size` `=` $cluster_size^ (`,` `stride` `=` $cluster_stride^)? `)`)? attr-dict `:` functional-type($value, $result)",
    traits(NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct SubgroupReduceOp {
    pub value: ValueId,
    #[attr(dialect = "gpu<all_reduce_op")]
    pub op: Attr,
    pub uniform: bool,
    #[attr(int = "i32")]
    pub cluster_size: Option<Attr>,
    #[attr(int = "i32", default = "1")]
    pub cluster_stride: Option<Attr>,
    pub result: Ty,
}
