use super::*;

/// `psubsw`（寄存器、寄存器）
#[mlir::op(
    "x86.psubsw_rr",
    asmfmt = "psubsw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F E9 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsubswRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
