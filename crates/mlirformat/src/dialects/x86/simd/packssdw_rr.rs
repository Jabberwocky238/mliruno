use super::*;

/// `packssdw`（寄存器、寄存器）
#[mlir::op(
    "x86.packssdw_rr",
    asmfmt = "packssdw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 6B /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PackssdwRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
