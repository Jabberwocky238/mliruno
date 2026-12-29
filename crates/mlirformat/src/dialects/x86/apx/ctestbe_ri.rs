use super::*;

/// `ctestbe`（寄存器、立即数）
#[mlir::op(
    "x86.ctestbe_ri",
    asmfmt = "ctestbe {dfv} $src1:r16, $imm:imm16 \
        | ctestbe {dfv} $src1:r32, $imm:imm32 \
        | ctestbe {dfv} $src1:r64, $imm:imm64 \
        | ctestbe {dfv} $src1:r8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0.SC6 F7 /0(src1) iw(imm) \
        | EVEX.128.MAP4.W0.SC6 F7 /0(src1) id(imm) \
        | EVEX.128.MAP4.W1.SC6 F7 /0(src1) id(imm) \
        | EVEX.128.MAP4.W0.SC6 F6 /0(src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct CtestbeRi {
    pub src1: ValueId,
    pub flags: ValueId,
    pub imm: i64,
    pub dfv: u8,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
