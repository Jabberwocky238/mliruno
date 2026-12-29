use super::*;

/// `punpcklwd`（寄存器、寄存器）
#[mlir::op(
    "x86.punpcklwd_rr",
    asmfmt = "punpcklwd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 61 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PunpcklwdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
