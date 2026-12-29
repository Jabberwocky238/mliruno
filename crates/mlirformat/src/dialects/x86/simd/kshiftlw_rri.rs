use super::*;

/// `kshiftlw`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.kshiftlw_rri",
    asmfmt = "kshiftlw $dst:k1, $src1:k2, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.W1 32 /r(dst, src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct KshiftlwRri {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Kreg,
}
