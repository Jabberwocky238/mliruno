use super::*;

#[mlir::op(
    "rocdl.raw.buffer.store",
    format = "$vdata `,` $rsrc `,` $offset `,` $soffset `,` $aux attr-dict `:` type($vdata)",
    traits(LLVM_Type(vdata), FixedVectorOfLengthAndType<4, I32>(rsrc), I32(offset), I32(soffset), AnyAttrOf<(ROCDL_NonAtomicBufferCachePolicyCompatAttr,)>(aux))
)]
pub struct RawBufferStoreOp {
    pub vdata: ValueId,
    #[dtype(is = "vector<4xi32>")]
    pub rsrc: ValueId,
    #[dtype(is = i32)]
    pub offset: ValueId,
    #[dtype(is = i32)]
    pub soffset: ValueId,
    pub aux: CachePolicy,
}
