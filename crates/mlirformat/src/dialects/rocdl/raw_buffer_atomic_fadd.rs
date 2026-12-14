use super::*;

#[mlir::op(
    "rocdl.raw.buffer.atomic.fadd",
    format = "$vdata `,` $rsrc `,` $offset `,` $soffset `,` $aux attr-dict `:` type($vdata)",
    traits(AllTypesMatch(res, vdata), AnyAttrOf<(ROCDL_AtomicBufferCachePolicyCompatAttr,)>(aux), LLVM_Type(vdata, res), FixedVectorOfLengthAndType<4, I32>(rsrc), I32(offset, soffset))
)]
pub struct RawBufferAtomicFAddOp {
    pub vdata: ValueId,
    #[dtype(is = "vector<4xi32>")]
    pub rsrc: ValueId,
    #[dtype(is = i32)]
    pub offset: ValueId,
    #[dtype(is = i32)]
    pub soffset: ValueId,
    pub aux: CachePolicy,
    pub res: Type<'static>,
}
