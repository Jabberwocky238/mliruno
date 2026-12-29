use super::*;

/// `kandq`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.kandq_rrr",
    asmfmt = "kandq $dst:k1, $src1:k2, $src2:k3",
    mcfmt = "VEX.256.0F.W1(src1) 41 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct KandqRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Kreg,
}
