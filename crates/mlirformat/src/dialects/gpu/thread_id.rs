use super::*;

use mlircontext::Attr;

#[mlir::op(
    "gpu.thread_id",
    format = "$dimension (`upper_bound` $upper_bound^)? attr-dict",
    traits(Pure, IndexAttr(upper_bound), Index(result))
)]
pub struct ThreadIdOp {
    pub dimension: Dimension,
    #[attr(int = "index")]
    pub upper_bound: Option<Attr>,
    #[dtype(is = index)]
    pub result: Ty,
}

impl ThreadIdOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(names);
}

/// MLIR 的 `GPU_IndexOp::getAsmResultNames`：op 名去掉 `gpu.`、加维度（`%thread_id_x`）
fn names(op: &ThreadIdOp, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    index_names("gpu.thread_id", op.dimension)
}
