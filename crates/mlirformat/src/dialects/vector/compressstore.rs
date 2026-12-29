use super::*;

use mlircontext::Attr;

#[mlir::op(
    "vector.compressstore",
    format = "$base `[` $indices `]` `,` $mask `,` $valueToStore attr-dict `:` type($base) `,` type($mask) `,` type($valueToStore)",
    traits(Writes(base), AnyMemRef(base), Index(indices), FixedVectorOfAnyRank<I1>(mask), AnyVectorOfNonZeroRank(value_to_store), CompressStore(base, indices, mask, value_to_store))
)]
pub struct CompressStoreOp {
    pub base: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    pub mask: ValueId,
    #[name = "valueToStore"]
    pub value_to_store: ValueId,
    #[attr(int = "i64")]
    pub alignment: Option<Attr>,
}
