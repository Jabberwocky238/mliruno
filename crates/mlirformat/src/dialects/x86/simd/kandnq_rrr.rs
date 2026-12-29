use super::*;

/// `kandnq`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.kandnq_rrr",
    asmfmt = "kandnq $dst:k1, $src1:k2, $src2:k3",
    mcfmt = "VEX.256.0F.W1(src1) 42 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct KandnqRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Kreg,
}
