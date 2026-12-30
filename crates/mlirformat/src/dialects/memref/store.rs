use super::*;

use mlircontext::Attr;

#[mlir::op(
    "memref.store",
    format = "$value `,` $memref `[` $indices `]` attr-dict `:` type($memref)",
    traits(IndexedAccess(memref, indices), Writes(memref))
)]
pub struct StoreOp {
    #[dtype(map(memref, crate::Shaped::elem_of))]
    pub value: ValueId,
    pub memref: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[attr(default = "false")]
    pub nontemporal: Option<Attr>,
    #[attr(int = "i64")]
    pub alignment: Option<Attr>,
}
