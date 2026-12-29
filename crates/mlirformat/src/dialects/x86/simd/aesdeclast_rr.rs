use super::*;

/// `aesdeclast`（寄存器、寄存器）
#[mlir::op(
    "x86.aesdeclast_rr",
    asmfmt = "aesdeclast $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 DF /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AesdeclastRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
