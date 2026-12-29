use super::*;

use mlircontext::Attr;

#[mlir::op(
    "vector.gather",
    format = "$base `[` $offsets `]` `[` $indices `]` `,` $mask `,` $pass_thru attr-dict `:` type($base) `,` type($indices) `,` type($mask) `,` type($pass_thru) `into` type($result)",
    traits(Reads(base), Index(offsets), VectorOfNonZeroRankOf<(AnyInteger, Index)>(indices), VectorOfNonZeroRankOf<I1>(mask), AnyVectorOfNonZeroRank(pass_thru), AnyVectorOfNonZeroRank(result), VectorGather(base, offsets, indices, mask, pass_thru, alignment, result))
)]
pub struct GatherOp {
    pub base: ValueId,
    #[dtype(is = index)]
    pub offsets: Vec<ValueId>,
    pub indices: ValueId,
    pub mask: ValueId,
    pub pass_thru: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attr>,
    pub result: Ty,
}
