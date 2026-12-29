use super::*;

use mlircontext::Attr;

#[mlir::op(
    "vector.load",
    format = "$base `[` $indices `]` attr-dict `:` type($base) `,` type($result)",
    traits(Load(base, indices, result), Reads(base))
)]
pub struct LoadOp {
    pub base: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    #[attr(default = "false")]
    pub nontemporal: Option<Attr>,
    #[attr(int = "i64")]
    pub alignment: Option<Attr>,
    pub result: Ty,
}
