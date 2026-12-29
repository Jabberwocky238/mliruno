use super::*;

/// `pminsb`（寄存器、寄存器）
#[mlir::op(
    "x86.pminsb_rr",
    asmfmt = "pminsb $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 38 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PminsbRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
