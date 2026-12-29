use super::*;

/// `punpckhwd`（寄存器、寄存器）
#[mlir::op(
    "x86.punpckhwd_rr",
    asmfmt = "punpckhwd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 69 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PunpckhwdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
