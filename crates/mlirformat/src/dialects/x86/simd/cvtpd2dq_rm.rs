use super::*;

/// `cvtpd2dq`（寄存器、内存）
#[mlir::op(
    "x86.cvtpd2dq_rm",
    asmfmt = "cvtpd2dq $dst:xmm1, $addr:m128",
    mcfmt = "F2 0F E6 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cvtpd2dqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
