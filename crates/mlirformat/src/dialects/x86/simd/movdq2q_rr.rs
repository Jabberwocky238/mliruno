use super::*;

/// `movdq2q`（寄存器、寄存器）
#[mlir::op(
    "x86.movdq2q_rr",
    asmfmt = "movdq2q $dst:mm1, $src1:xmm2",
    mcfmt = "F2 0F D6 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Movdq2qRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Mmx,
}
