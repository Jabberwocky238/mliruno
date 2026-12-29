use super::*;

/// `phsubw`（寄存器、寄存器）
#[mlir::op(
    "x86.phsubw_rr",
    asmfmt = "phsubw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 05 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PhsubwRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
