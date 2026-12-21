use super::*;

#[mlir::op(
    "gpu.subgroup_id",
    format = "(`upper_bound` $upper_bound^)? attr-dict `:` type($result)",
    traits(Pure, IndexAttr(upper_bound), Index(result))
)]
pub struct SubgroupIdOp {
    #[attr(int = "index")]
    pub upper_bound: Option<Attribute<'static>>,
    #[dtype(is = index)]
    pub result: Ty,
}
