use super::*;

/// `ctests`（寄存器、立即数）
#[mlir::op(
    "x86.ctests_ri",
    asmfmt = "ctests {dfv} $src1:r16, $imm:imm16 \
        | ctests {dfv} $src1:r32, $imm:imm32 \
        | ctests {dfv} $src1:r64, $imm:imm64 \
        | ctests {dfv} $src1:r8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0.SC8 F7 /0(src1) iw(imm) \
        | EVEX.128.MAP4.W0.SC8 F7 /0(src1) id(imm) \
        | EVEX.128.MAP4.W1.SC8 F7 /0(src1) id(imm) \
        | EVEX.128.MAP4.W0.SC8 F6 /0(src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct CtestsRi {
    pub src1: ValueId,
    pub flags: ValueId,
    pub imm: i64,
    pub dfv: u8,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
