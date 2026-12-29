use super::*;

/// `kshiftlq`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.kshiftlq_rri",
    asmfmt = "kshiftlq $dst:k1, $src1:k2, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.W1 33 /r(dst, src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct KshiftlqRri {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Kreg,
}
