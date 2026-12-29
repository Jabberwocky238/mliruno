use super::*;

/// `ctestle`（寄存器、立即数）
#[mlir::op(
    "x86.ctestle_ri",
    asmfmt = "ctestle {dfv} $src1:r16, $imm:imm16 \
        | ctestle {dfv} $src1:r32, $imm:imm32 \
        | ctestle {dfv} $src1:r64, $imm:imm64 \
        | ctestle {dfv} $src1:r8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0.SC14 F7 /0(src1) iw(imm) \
        | EVEX.128.MAP4.W0.SC14 F7 /0(src1) id(imm) \
        | EVEX.128.MAP4.W1.SC14 F7 /0(src1) id(imm) \
        | EVEX.128.MAP4.W0.SC14 F6 /0(src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct CtestleRi {
    pub src1: ValueId,
    pub flags: ValueId,
    pub imm: i64,
    pub dfv: u8,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
