use super::*;

/// `pmuldq`（寄存器、寄存器）
#[mlir::op(
    "x86.pmuldq_rr",
    asmfmt = "pmuldq $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 28 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PmuldqRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
