use super::*;

/// `shld`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.shld_rrri",
    asmfmt = "shld $dst:r16, $src2:r16, $src3:r16, $imm:imm8 \
        | shld $dst:r32, $src2:r32, $src3:r32, $imm:imm8 \
        | shld $dst:r64, $src2:r64, $src3:r64, $imm:imm8",
    mcfmt = "w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) 24 /r(src3, src2) ib(imm) \
        | w32: EVEX.128.MAP4.W0.ND(dst) 24 /r(src3, src2) ib(imm) \
        | w64: EVEX.128.MAP4.W1.ND(dst) 24 /r(src3, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct ShldRrri {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub src3: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
