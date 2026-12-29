use super::*;

/// `kxorb`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.kxorb_rrr",
    asmfmt = "kxorb $dst:k1, $src1:k2, $src2:k3",
    mcfmt = "VEX.256.66.0F.W0(src1) 47 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct KxorbRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Kreg,
}
