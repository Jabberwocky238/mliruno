use super::*;

#[mlir::op(
    "gpu.subgroup_mma_store_matrix",
    format = "$src`,` $dstMemref`[`$indices`]` attr-dict `:` type($src)`,` type($dstMemref)"
)]
pub struct SubgroupMmaStoreMatrixOp {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(dst_memref_ty, name = "dstMemref")]
    pub dst_memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[attr(name = "leadDimension", int = "index")]
    pub lead_dimension: Attribute<'static>,
    pub transpose: bool,
    pub src_ty: Type<'static>,
    pub dst_memref_ty: Type<'static>,
    #[dtype(is = index)]
    pub indices_ty: Type<'static>,
}
