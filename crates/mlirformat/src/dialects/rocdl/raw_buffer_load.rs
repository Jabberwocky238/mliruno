use super::*;

#[mlir::op(
    "rocdl.raw.buffer.load",
    format = "$rsrc `,` $offset `,` $soffset `,` $aux attr-dict `:` type($res)",
    traits(FixedVectorOfLengthAndType<4, I32>(rsrc), I32(offset), I32(soffset), LLVM_Type(res), AnyAttrOf<(ROCDL_NonAtomicBufferCachePolicyCompatAttr,)>(aux))
)]
pub struct RawBufferLoadOp {
    #[dtype(is = "vector<4xi32>")]
    pub rsrc: ValueId,
    #[dtype(is = i32)]
    pub offset: ValueId,
    #[dtype(is = i32)]
    pub soffset: ValueId,
    pub aux: CachePolicy,
    pub res: Type<'static>,
}
