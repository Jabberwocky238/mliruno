use super::*;

#[mlir::op(
    "gpu.subgroup_mma_insert_thread_local",
    format = "$value`,` $matrix`[`$indices`]` attr-dict `:` type($value)`,` type($matrix) `->` type($res)",
    traits(Pure, AnyTypeOf<AnyIntegerOrFloat>(value), AnyTypeOf<GPU_MMAMatrix>(matrix, res), Index(indices))
)]
pub struct SubgroupMmaInsertThreadLocalOp {
    #[dtype(map(matrix, crate::Shaped::elem_of))]
    pub value: ValueId,
    pub matrix: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    pub res: Ty,
}
