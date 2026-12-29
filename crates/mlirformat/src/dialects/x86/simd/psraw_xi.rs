use super::*;

/// `psraw`（MMX 寄存器、立即数）
#[mlir::op(
    "x86.psraw_xi",
    asmfmt = "psraw $dst:mm1, $imm:imm8",
    mcfmt = "0F 71 /4({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PsrawXi {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Mmx,
}
