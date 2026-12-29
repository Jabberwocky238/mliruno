use super::*;

/// `kxnord`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.kxnord_rrr",
    asmfmt = "kxnord $dst:k1, $src1:k2, $src2:k3",
    mcfmt = "VEX.256.66.0F.W1(src1) 46 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct KxnordRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Kreg,
}
