use super::*;

/// `ctestno`（寄存器、立即数）
#[mlir::op(
    "x86.ctestno_ri",
    asmfmt = "ctestno {dfv} $src1:r16, $imm:imm16 \
        | ctestno {dfv} $src1:r32, $imm:imm32 \
        | ctestno {dfv} $src1:r64, $imm:imm64 \
        | ctestno {dfv} $src1:r8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0.SC1 F7 /0(src1) iw(imm) \
        | EVEX.128.MAP4.W0.SC1 F7 /0(src1) id(imm) \
        | EVEX.128.MAP4.W1.SC1 F7 /0(src1) id(imm) \
        | EVEX.128.MAP4.W0.SC1 F6 /0(src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct CtestnoRi {
    pub src1: ValueId,
    pub flags: ValueId,
    pub imm: i64,
    pub dfv: u8,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
