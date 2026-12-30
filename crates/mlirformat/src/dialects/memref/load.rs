use super::*;

use mlircontext::Attr;

#[mlir::op(
    "memref.load",
    format = "$memref `[` $indices `]` attr-dict `:` type($memref)",
    traits(IndexedAccess(memref, indices), Reads(memref))
)]
pub struct LoadOp {
    pub memref: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[attr(default = "false")]
    pub nontemporal: Option<Attr>,
    #[attr(int = "i64")]
    pub alignment: Option<Attr>,
    #[attr(default = "false")]
    pub invariant: Option<Attr>,
    #[dtype(map(memref, crate::Shaped::elem_of))]
    pub result: Ty,
}
