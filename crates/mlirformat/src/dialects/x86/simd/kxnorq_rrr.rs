use super::*;

/// `kxnorq`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.kxnorq_rrr",
    asmfmt = "kxnorq $dst:k1, $src1:k2, $src2:k3",
    mcfmt = "VEX.256.0F.W1(src1) 46 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct KxnorqRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Kreg,
}
