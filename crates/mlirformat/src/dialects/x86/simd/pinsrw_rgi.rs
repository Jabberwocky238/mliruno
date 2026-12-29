use super::*;

/// `pinsrw`（寄存器、通用寄存器、立即数）
#[mlir::op(
    "x86.pinsrw_rgi",
    asmfmt = "pinsrw $dst:xmm1, $src2:r32, $imm:imm8",
    mcfmt = "66 0F C4 /r({dst, src1}, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PinsrwRgi {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
