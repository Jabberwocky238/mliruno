use super::*;

/// `sha1rnds4`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.sha1rnds4_rri",
    asmfmt = "sha1rnds4 $dst:xmm1, $src2:xmm2, $imm:imm8",
    mcfmt = "0F 3A CC /r({dst, src1}, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct Sha1rnds4Rri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
