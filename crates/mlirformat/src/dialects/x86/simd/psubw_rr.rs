use super::*;

/// `psubw`（寄存器、寄存器）
#[mlir::op(
    "x86.psubw_rr",
    asmfmt = "psubw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F F9 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsubwRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
