use super::*;

#[mlir::op(
    "rocdl.s.get.named.barrier.state",
    format = "$ptr attr-dict `:` qualified(type($ptr)) `->` type($res)"
)]
pub struct GetNamedBarrierStateOp {
    pub ptr: ValueId,
    pub res: Type<'static>,
}
