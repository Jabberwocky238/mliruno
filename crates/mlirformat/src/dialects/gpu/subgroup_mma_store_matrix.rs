use super::*;

#[mlir::op(
    "gpu.subgroup_mma_store_matrix",
    format = "$src`,` $dstMemref`[`$indices`]` attr-dict `:` type($src)`,` type($dstMemref)",
    traits(Writes(dst_memref), WritesAny)
)]
pub struct SubgroupMmaStoreMatrixOp {
    pub src: ValueId,
    #[name = "dstMemref"]
    pub dst_memref: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[name = "leadDimension"]
    #[attr(int = "index")]
    pub lead_dimension: Attribute<'static>,
    pub transpose: bool,
}
