use super::*;

/// `kshiftrd`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.kshiftrd_rri",
    asmfmt = "kshiftrd $dst:k1, $src1:k2, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.W0 31 /r(dst, src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct KshiftrdRri {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Kreg,
}
