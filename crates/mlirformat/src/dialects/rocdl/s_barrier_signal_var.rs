use super::*;

#[mlir::op(
    "rocdl.s.barrier.signal.var",
    format = "$ptr `member_cnt` `=` $memberCnt attr-dict `:` qualified(type($ptr))"
)]
pub struct BarrierSignalVarOp {
    pub ptr: ValueId,
    #[name = "memberCnt"]
    #[attr(int = "i32")]
    pub member_cnt: Attribute<'static>,
}
