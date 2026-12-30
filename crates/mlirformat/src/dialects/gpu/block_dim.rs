use super::*;

use mlircontext::Attr;

#[mlir::op(
    "gpu.block_dim",
    format = "$dimension (`upper_bound` $upper_bound^)? attr-dict",
    traits(Pure, IndexAttr(upper_bound), Index(result))
)]
pub struct BlockDimOp {
    pub dimension: Dimension,
    #[attr(int = "index")]
    pub upper_bound: Option<Attr>,
    #[dtype(is = index)]
    pub result: Ty,
}

impl BlockDimOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(names);
}

/// MLIR 的 `GPU_IndexOp::getAsmResultNames`：op 名去掉 `gpu.`、加维度（`%block_dim_x`）
fn names(op: &BlockDimOp, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    index_names("gpu.block_dim", op.dimension)
}
