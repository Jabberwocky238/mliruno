use super::*;

/// `sar`（寄存器、立即数）
#[mlir::op(
    "x86.sar_nf_ri",
    asmfmt = "{nf} sar $dst:r16, $imm:imm8 \
        | {nf} sar $dst:r32, $imm:imm8 \
        | {nf} sar $dst:r64, $imm:imm8 \
        | {nf} sar $dst:r8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF C1 /7({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W0.NF C1 /7({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W1.NF C1 /7({dst, src1}) ib(imm) \
        | EVEX.128.MAP4.W0.NF C0 /7({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct SarNfRi {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
