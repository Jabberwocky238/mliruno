use super::*;

/// `pmaxsw`（寄存器、寄存器）
#[mlir::op(
    "x86.pmaxsw_rr",
    asmfmt = "pmaxsw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F EE /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PmaxswRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
