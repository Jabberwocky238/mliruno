use super::*;

/// `sub`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.sub_nf_rri",
    asmfmt = "{nf} sub $dst:r8, $src2:r8, $imm:imm8 \
        | {nf} sub $dst:r16, $src2:r16, $imm:imm16 \
        | {nf} sub $dst:r16, $src2:r16, $imm:imm16 \
        | {nf} sub $dst:r32, $src2:r32, $imm:imm32 \
        | {nf} sub $dst:r32, $src2:r32, $imm:imm32 \
        | {nf} sub $dst:r64, $src2:r64, $imm:imm64 \
        | {nf} sub $dst:r64, $src2:r64, $imm:imm64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND.NF({dst, src1}) 80 /5(src2) ib(imm) \
        | w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) 83 /5(src2) ib(imm) \
        | w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) 81 /5(src2) iw(imm) \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) 83 /5(src2) ib(imm) \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) 81 /5(src2) id(imm) \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) 81 /5(src2) id(imm) \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) 83 /5(src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct SubNfRri {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
