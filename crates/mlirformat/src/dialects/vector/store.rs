use super::*;

use mlircontext::Attr;

#[mlir::op(
    "vector.store",
    format = "$valueToStore `,` $base `[` $indices `]` attr-dict `:` type($base) `,` type($valueToStore)",
    traits(Store(value_to_store, base, indices), Writes(base))
)]
pub struct StoreOp {
    #[name = "valueToStore"]
    pub value_to_store: ValueId,
    pub base: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[attr(default = "false")]
    pub nontemporal: Option<Attr>,
    #[attr(int = "i64")]
    pub alignment: Option<Attr>,
}
