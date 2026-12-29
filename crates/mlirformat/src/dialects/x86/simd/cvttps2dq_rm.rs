use super::*;

/// `cvttps2dq`（寄存器、内存）
#[mlir::op(
    "x86.cvttps2dq_rm",
    asmfmt = "cvttps2dq $dst:xmm1, $addr:m128",
    mcfmt = "F3 0F 5B /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cvttps2dqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
