use super::*;

#[mlir::op(
    "gpu.subgroup_mma_load_matrix",
    format = "$srcMemref`[`$indices`]` attr-dict `:` type($srcMemref) `->` type($res)",
    traits(Reads(src_memref), ReadsAny, AnyTypeOf<GPU_MMAMemRef>(src_memref), Index(indices), IndexAttr(lead_dimension), AnyTypeOf<GPU_MMAMatrix>(res), MmaLoad(src_memref, res))
)]
pub struct SubgroupMmaLoadMatrixOp {
    #[name = "srcMemref"]
    pub src_memref: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[name = "leadDimension"]
    #[attr(int = "index")]
    pub lead_dimension: Attribute<'static>,
    pub transpose: bool,
    pub res: Type<'static>,
}
