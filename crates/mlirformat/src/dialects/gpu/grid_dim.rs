use super::*;

#[mlir::op(
    "gpu.grid_dim",
    asm_names = names,
    format = "$dimension (`upper_bound` $upper_bound^)? attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, IndexAttr(upper_bound), Index(result))
)]
pub struct GridDimOp {
    #[attr(dialect = "gpu<dim")]
    pub dimension: Attribute<'static>,
    #[attr(int = "index")]
    pub upper_bound: Option<Attribute<'static>>,
    #[dtype(is = index)]
    pub result: Type<'static>,
}

/// MLIR 的 `GPU_IndexOp::getAsmResultNames`：op 名去掉 `gpu.`、加维度（`%grid_dim_x`）
fn names(op: &GridDimOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    index_names("gpu.grid_dim", &op.dimension)
}
