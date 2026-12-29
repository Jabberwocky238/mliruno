use super::*;

/// `paddq`（寄存器、寄存器）
#[mlir::op(
    "x86.paddq_rr",
    asmfmt = "paddq $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F D4 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PaddqRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
