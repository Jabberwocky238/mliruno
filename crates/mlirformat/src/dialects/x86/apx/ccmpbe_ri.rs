use super::*;

/// `ccmpbe`（寄存器、立即数）
#[mlir::op(
    "x86.ccmpbe_ri",
    asmfmt = "ccmpbe {dfv} $src1:r16, $imm:imm16 \
        | ccmpbe {dfv} $src1:r16, $imm:imm16 \
        | ccmpbe {dfv} $src1:r32, $imm:imm32 \
        | ccmpbe {dfv} $src1:r32, $imm:imm32 \
        | ccmpbe {dfv} $src1:r64, $imm:imm64 \
        | ccmpbe {dfv} $src1:r64, $imm:imm64 \
        | ccmpbe {dfv} $src1:r8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0.SC6 81 /7(src1) iw(imm) \
        | EVEX.128.66.MAP4.W0.SC6 83 /7(src1) ib(imm) \
        | EVEX.128.MAP4.W0.SC6 81 /7(src1) id(imm) \
        | EVEX.128.MAP4.W0.SC6 83 /7(src1) ib(imm) \
        | EVEX.128.MAP4.W1.SC6 81 /7(src1) id(imm) \
        | EVEX.128.MAP4.W1.SC6 83 /7(src1) ib(imm) \
        | EVEX.128.MAP4.W0.SC6 80 /7(src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct CcmpbeRi {
    pub src1: ValueId,
    pub flags: ValueId,
    pub imm: i64,
    pub dfv: u8,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
