use super::*;

/// `packusdw`（寄存器、寄存器）
#[mlir::op(
    "x86.packusdw_rr",
    asmfmt = "packusdw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 2B /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PackusdwRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
