use super::*;

/// `punpckldq`（寄存器、寄存器）
#[mlir::op(
    "x86.punpckldq_rr",
    asmfmt = "punpckldq $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 62 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PunpckldqRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
