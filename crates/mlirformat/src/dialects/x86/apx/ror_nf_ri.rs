use super::*;

/// `ror`（寄存器、立即数）
#[mlir::op(
    "x86.ror_nf_ri",
    asmfmt = "{nf} ror $dst:r16, $imm:imm8 \
        | {nf} ror $dst:r32, $imm:imm8 \
        | {nf} ror $dst:r64, $imm:imm8 \
        | {nf} ror $dst:r8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF C1 /1({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W0.NF C1 /1({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W1.NF C1 /1({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W0.NF C0 /1({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct RorNfRi {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
