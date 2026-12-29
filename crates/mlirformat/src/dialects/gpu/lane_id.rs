use super::*;

use mlircontext::Attr;

#[mlir::op(
    "gpu.lane_id",
    format = "(`upper_bound` $upper_bound^)? attr-dict",
    traits(Pure, IndexAttr(upper_bound), Index(result))
)]
pub struct LaneIdOp {
    #[attr(int = "index")]
    pub upper_bound: Option<Attr>,
    #[dtype(is = index)]
    pub result: Ty,
}
