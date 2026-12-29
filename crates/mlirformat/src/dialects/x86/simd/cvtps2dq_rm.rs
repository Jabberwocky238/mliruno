use super::*;

/// `cvtps2dq`（寄存器、内存）
#[mlir::op(
    "x86.cvtps2dq_rm",
    asmfmt = "cvtps2dq $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 5B /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cvtps2dqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
