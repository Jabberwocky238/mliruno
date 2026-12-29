use super::*;

/// `cvtpi2ps`（寄存器、寄存器）
#[mlir::op(
    "x86.cvtpi2ps_rr",
    asmfmt = "cvtpi2ps $dst:xmm1, $src2:mm2",
    mcfmt = "0F 2A /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct Cvtpi2psRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
