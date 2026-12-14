use super::*;

#[mlir::op(
    "gpu.global_id",
    asm_names = names,
    format = "$dimension (`upper_bound` $upper_bound^)? attr-dict",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, IndexAttr(upper_bound), Index(result))
)]
pub struct GlobalIdOp {
    #[attr(dialect = "gpu<dim")]
    pub dimension: Attribute<'static>,
    #[attr(int = "index")]
    pub upper_bound: Option<Attribute<'static>>,
    #[dtype(is = index)]
    pub result: Type<'static>,
}

/// MLIR 的 `GPU_IndexOp::getAsmResultNames`：op 名去掉 `gpu.`、加维度（`%global_id_x`）
fn names(op: &GlobalIdOp, _: &SsaCfg<'_>) -> Vec<Option<String>> {
    index_names("gpu.global_id", &op.dimension)
}
