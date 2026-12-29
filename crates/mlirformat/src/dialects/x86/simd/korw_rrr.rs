use super::*;

/// `korw`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.korw_rrr",
    asmfmt = "korw $dst:k1, $src1:k2, $src2:k3",
    mcfmt = "VEX.256.0F.W0(src1) 45 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct KorwRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Kreg,
}
