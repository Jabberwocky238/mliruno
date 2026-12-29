use super::*;

/// `movlhps`（寄存器、寄存器）
#[mlir::op(
    "x86.movlhps_rr",
    asmfmt = "movlhps $dst:xmm1, $src2:xmm2",
    mcfmt = "0F 16 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct MovlhpsRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
