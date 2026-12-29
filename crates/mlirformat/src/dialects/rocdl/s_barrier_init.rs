use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.s.barrier.init",
    format = "$ptr `member_cnt` `=` $memberCnt attr-dict `:` qualified(type($ptr))",
    traits(LLVM_PointerInAddressSpace<3>(ptr), I32Attr(member_cnt))
)]
pub struct BarrierInitOp {
    pub ptr: ValueId,
    #[name = "memberCnt"]
    #[attr(int = "i32")]
    pub member_cnt: Attr,
}
