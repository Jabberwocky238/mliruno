use super::*;

/// `phsubsw`（寄存器、寄存器）
#[mlir::op(
    "x86.phsubsw_rr",
    asmfmt = "phsubsw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 07 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PhsubswRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
