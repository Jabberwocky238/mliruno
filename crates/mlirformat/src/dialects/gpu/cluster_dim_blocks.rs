use super::*;

use mlircontext::Attr;

#[mlir::op(
    "gpu.cluster_dim_blocks",
    asm_names = names,
    format = "$dimension (`upper_bound` $upper_bound^)? attr-dict",
    traits(Pure, IndexAttr(upper_bound), Index(result))
)]
pub struct ClusterDimBlocksOp {
    #[attr(dialect = "gpu<dim")]
    pub dimension: Attr,
    #[attr(int = "index")]
    pub upper_bound: Option<Attr>,
    #[dtype(is = index)]
    pub result: Ty,
}

/// MLIR 的 `GPU_IndexOp::getAsmResultNames`：op 名去掉 `gpu.`、加维度（`%cluster_dim_blocks_x`）
fn names(op: &ClusterDimBlocksOp, ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    index_names("gpu.cluster_dim_blocks", ssa.cfg().interners(), op.dimension)
}
