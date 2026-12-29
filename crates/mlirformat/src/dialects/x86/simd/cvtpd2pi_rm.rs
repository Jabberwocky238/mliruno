use super::*;

/// `cvtpd2pi`（寄存器、内存）
#[mlir::op(
    "x86.cvtpd2pi_rm",
    asmfmt = "cvtpd2pi $dst:mm1, $addr:m128",
    mcfmt = "66 0F 2D /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cvtpd2piRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
