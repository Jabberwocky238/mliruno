use super::*;

use mlircontext::Attr;

#[mlir::op(
    "gpu.subgroup_mma_store_matrix",
    format = "$src`,` $dstMemref`[`$indices`]` attr-dict `:` type($src)`,` type($dstMemref)",
    traits(Writes(dst_memref), WritesAny, AnyTypeOf<GPU_MMAStoreSrc>(src), AnyTypeOf<GPU_MMAMemRef>(dst_memref), Index(indices), IndexAttr(lead_dimension), MmaStore(src, dst_memref))
)]
pub struct SubgroupMmaStoreMatrixOp {
    pub src: ValueId,
    #[name = "dstMemref"]
    pub dst_memref: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[name = "leadDimension"]
    #[attr(int = "index")]
    pub lead_dimension: Attr,
    pub transpose: bool,
}
