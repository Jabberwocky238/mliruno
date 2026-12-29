use super::*;

/// `paddsw`（寄存器、寄存器）
#[mlir::op(
    "x86.paddsw_rr",
    asmfmt = "paddsw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F ED /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PaddswRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
