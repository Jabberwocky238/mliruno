use super::*;

#[mlir::op(
    "rocdl.s.barrier.init",
    format = "$ptr `member_cnt` `=` $memberCnt attr-dict `:` qualified(type($ptr))"
)]
pub struct BarrierInitOp {
    pub ptr: ValueId,
    #[name = "memberCnt"]
    #[attr(int = "i32")]
    pub member_cnt: Attribute<'static>,
}
