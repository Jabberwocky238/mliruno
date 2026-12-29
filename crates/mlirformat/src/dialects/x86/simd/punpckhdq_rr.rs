use super::*;

/// `punpckhdq`（寄存器、寄存器）
#[mlir::op(
    "x86.punpckhdq_rr",
    asmfmt = "punpckhdq $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 6A /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PunpckhdqRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
