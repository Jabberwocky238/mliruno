use super::*;

/// `paddsb`（寄存器、寄存器）
#[mlir::op(
    "x86.paddsb_rr",
    asmfmt = "paddsb $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F EC /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PaddsbRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
