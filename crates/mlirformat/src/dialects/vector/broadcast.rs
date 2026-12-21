use super::*;

#[mlir::op(
    "vector.broadcast",
    format = "$source attr-dict `:` type($source) `to` type($vector)",
    traits(Pure, Broadcast(source, vector))
)]
pub struct BroadcastOp {
    pub source: ValueId,
    pub vector: Ty,
}
