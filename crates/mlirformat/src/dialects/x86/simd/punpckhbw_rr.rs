use super::*;

/// `punpckhbw`（寄存器、寄存器）
#[mlir::op(
    "x86.punpckhbw_rr",
    asmfmt = "punpckhbw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 68 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PunpckhbwRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
