use super::*;

/// `and`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.and_nf_rri",
    asmfmt = "{nf} and $dst:r8, $src2:r8, $imm:imm8 \
        | {nf} and $dst:r16, $src2:r16, $imm:imm16 \
        | {nf} and $dst:r16, $src2:r16, $imm:imm16 \
        | {nf} and $dst:r32, $src2:r32, $imm:imm32 \
        | {nf} and $dst:r32, $src2:r32, $imm:imm32 \
        | {nf} and $dst:r64, $src2:r64, $imm:imm64 \
        | {nf} and $dst:r64, $src2:r64, $imm:imm64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND.NF({dst, src1}) 80 /4(src2) ib(imm) \
        | w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) 83 /4(src2) ib(imm) \
        | w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) 81 /4(src2) iw(imm) \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) 83 /4(src2) ib(imm) \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) 81 /4(src2) id(imm) \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) 81 /4(src2) id(imm) \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) 83 /4(src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct AndNfRri {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
