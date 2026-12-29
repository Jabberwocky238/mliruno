use super::*;

/// `phaddsw`（寄存器、寄存器）
#[mlir::op(
    "x86.phaddsw_rr",
    asmfmt = "phaddsw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 03 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PhaddswRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
