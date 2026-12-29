use super::*;

/// `xor`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.xor_nf_rri",
    asmfmt = "{nf} xor $dst:r8, $src2:r8, $imm:imm8 \
        | {nf} xor $dst:r16, $src2:r16, $imm:imm16 \
        | {nf} xor $dst:r16, $src2:r16, $imm:imm16 \
        | {nf} xor $dst:r32, $src2:r32, $imm:imm32 \
        | {nf} xor $dst:r32, $src2:r32, $imm:imm32 \
        | {nf} xor $dst:r64, $src2:r64, $imm:imm64 \
        | {nf} xor $dst:r64, $src2:r64, $imm:imm64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND.NF({dst, src1}) 80 /6(src2) ib(imm) \
        | w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) 83 /6(src2) ib(imm) \
        | w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) 81 /6(src2) iw(imm) \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) 83 /6(src2) ib(imm) \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) 81 /6(src2) id(imm) \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) 81 /6(src2) id(imm) \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) 83 /6(src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct XorNfRri {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
