use super::*;

/// `aesdec`（寄存器、寄存器）
#[mlir::op(
    "x86.aesdec_rr",
    asmfmt = "aesdec $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 DE /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AesdecRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
