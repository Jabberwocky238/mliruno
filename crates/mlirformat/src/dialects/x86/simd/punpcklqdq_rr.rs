use super::*;

/// `punpcklqdq`（寄存器、寄存器）
#[mlir::op(
    "x86.punpcklqdq_rr",
    asmfmt = "punpcklqdq $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 6C /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PunpcklqdqRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
