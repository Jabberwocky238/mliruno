use super::*;

/// `pslld`（MMX 寄存器、立即数）
#[mlir::op(
    "x86.pslld_xi",
    asmfmt = "pslld $dst:mm1, $imm:imm8",
    mcfmt = "0F 72 /6({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PslldXi {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Mmx,
}
