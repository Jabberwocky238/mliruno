use super::*;

/// `unpckhpd`（寄存器、寄存器）
#[mlir::op(
    "x86.unpckhpd_rr",
    asmfmt = "unpckhpd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 15 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct UnpckhpdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
