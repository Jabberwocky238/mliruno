use super::*;

use mlircontext::Attr;

#[mlir::op(
    "gpu.all_reduce",
    format = "` ` (`` $op^)? $value (`uniform` $uniform^)? $body attr-dict `:` functional-type($value, $result)",
    traits(IsIsolatedFromAbove, SameOperandsAndResultType)
)]
pub struct AllReduceOp {
    pub value: ValueId,
    #[attr(dialect = "gpu<all_reduce_op")]
    pub op: Option<Attr>,
    pub uniform: bool,
    pub body: RegionId,
    pub result: Ty,
}
