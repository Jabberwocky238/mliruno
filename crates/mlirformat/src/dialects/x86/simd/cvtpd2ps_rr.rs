use super::*;

/// `cvtpd2ps`（寄存器、寄存器）
#[mlir::op(
    "x86.cvtpd2ps_rr",
    asmfmt = "cvtpd2ps $dst:xmm1, $src1:xmm2",
    mcfmt = "66 0F 5A /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Cvtpd2psRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
