use super::*;

#[mlir::op(
    "gpu.subgroup_mma_extract_thread_local",
    format = "$matrix`[`$indices`]` attr-dict `:` type($matrix) `->` type($res)",
    traits(Pure, AnyTypeOf<GPU_MMAMatrix>(matrix), Index(indices), AnyTypeOf<AnyIntegerOrFloat>(res))
)]
pub struct SubgroupMmaExtractThreadLocalOp {
    pub matrix: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[dtype(map(matrix, crate::Shaped::elem_of))]
    pub res: Ty,
}
