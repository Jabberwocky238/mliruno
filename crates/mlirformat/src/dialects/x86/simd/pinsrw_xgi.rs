use super::*;

/// `pinsrw`（MMX 寄存器、通用寄存器、立即数）
#[mlir::op(
    "x86.pinsrw_xgi",
    asmfmt = "pinsrw $dst:mm1, $src2:r32, $imm:imm8",
    mcfmt = "0F C4 /r({dst, src1}, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PinsrwXgi {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Mmx,
}
