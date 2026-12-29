use super::*;

use mlircontext::Attr;

#[mlir::op(
    "vector.maskedstore",
    format = "$base `[` $indices `]` `,` $mask `,` $valueToStore attr-dict `:` type($base) `,` type($mask) `,` type($valueToStore)",
    traits(Writes(base), AnyMemRef(base), Index(indices), VectorOfNonZeroRankOf<I1>(mask), AnyVectorOfNonZeroRank(value_to_store), MaskedStore(base, indices, mask, value_to_store))
)]
pub struct MaskedStoreOp {
    pub base: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    pub mask: ValueId,
    #[name = "valueToStore"]
    pub value_to_store: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attr>,
}
