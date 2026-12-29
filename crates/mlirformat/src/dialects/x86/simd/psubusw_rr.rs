use super::*;

/// `psubusw`（寄存器、寄存器）
#[mlir::op(
    "x86.psubusw_rr",
    asmfmt = "psubusw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F D9 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsubuswRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
