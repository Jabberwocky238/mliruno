use super::*;

#[mlir::op(
    "vector.maskedload",
    format = "$base `[` $indices `]` `,` $mask `,` $pass_thru attr-dict `:` type($base) `,` type($mask) `,` type($pass_thru) `into` type($result)",
    traits(Reads(base), AnyMemRef(base), Index(indices), VectorOfNonZeroRankOf<I1>(mask), AnyVectorOfNonZeroRank(pass_thru), AnyVectorOfNonZeroRank(result), MaskedLoad(base, indices, mask, pass_thru, result))
)]
pub struct MaskedLoadOp {
    pub base: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    pub mask: ValueId,
    pub pass_thru: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    pub result: Type<'static>,
}
