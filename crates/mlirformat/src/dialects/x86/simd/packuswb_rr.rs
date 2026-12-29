use super::*;

/// `packuswb`（寄存器、寄存器）
#[mlir::op(
    "x86.packuswb_rr",
    asmfmt = "packuswb $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 67 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PackuswbRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
