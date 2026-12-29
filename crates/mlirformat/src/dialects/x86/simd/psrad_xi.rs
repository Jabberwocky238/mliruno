use super::*;

/// `psrad`（MMX 寄存器、立即数）
#[mlir::op(
    "x86.psrad_xi",
    asmfmt = "psrad $dst:mm1, $imm:imm8",
    mcfmt = "0F 72 /4({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PsradXi {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Mmx,
}
