use super::*;

/// `punpckhqdq`（寄存器、寄存器）
#[mlir::op(
    "x86.punpckhqdq_rr",
    asmfmt = "punpckhqdq $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 6D /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PunpckhqdqRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
