use super::*;

/// `neg`（寄存器）
#[mlir::op(
    "x86.neg_nf_r",
    asmfmt = "{nf} neg $dst:r16 \
        | {nf} neg $dst:r32 \
        | {nf} neg $dst:r64 \
        | {nf} neg $dst:r8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF F7 /3({dst, src1}) \
        | EVEX.128.MAP4.W0.NF F7 /3({dst, src1}) \
        | EVEX.128.MAP4.W1.NF F7 /3({dst, src1}) \
        | EVEX.128.MAP4.W0.NF F6 /3({dst, src1})"
)]
#[derive(PartialEq)]
pub struct NegNfR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
