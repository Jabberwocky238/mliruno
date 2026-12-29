use super::*;

/// `kandnw`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.kandnw_rrr",
    asmfmt = "kandnw $dst:k1, $src1:k2, $src2:k3",
    mcfmt = "VEX.256.0F.W0(src1) 42 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct KandnwRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Kreg,
}
