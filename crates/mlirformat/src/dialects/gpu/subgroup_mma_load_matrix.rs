use super::*;

#[mlir::op(
    "gpu.subgroup_mma_load_matrix",
    format = "$srcMemref`[`$indices`]` attr-dict `:` type($srcMemref) `->` type($res)",
    traits(Reads(src_memref), ReadsAny)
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
