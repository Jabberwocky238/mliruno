use super::*;

/// `packsswb`（寄存器、寄存器）
#[mlir::op(
    "x86.packsswb_rr",
    asmfmt = "packsswb $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 63 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PacksswbRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
