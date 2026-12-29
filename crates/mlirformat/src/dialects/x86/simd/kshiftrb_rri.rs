use super::*;

/// `kshiftrb`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.kshiftrb_rri",
    asmfmt = "kshiftrb $dst:k1, $src1:k2, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.W0 30 /r(dst, src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct KshiftrbRri {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Kreg,
}
