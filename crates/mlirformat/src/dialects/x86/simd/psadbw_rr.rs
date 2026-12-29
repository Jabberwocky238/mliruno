use super::*;

/// `psadbw`（寄存器、寄存器）
#[mlir::op(
    "x86.psadbw_rr",
    asmfmt = "psadbw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F F6 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsadbwRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
