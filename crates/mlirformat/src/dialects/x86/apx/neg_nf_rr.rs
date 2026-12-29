use super::*;

/// `neg`（寄存器、寄存器）
#[mlir::op(
    "x86.neg_nf_rr",
    asmfmt = "{nf} neg $dst:r8, $src2:r8 \
        | {nf} neg $dst:r16, $src2:r16 \
        | {nf} neg $dst:r32, $src2:r32 \
        | {nf} neg $dst:r64, $src2:r64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND.NF({dst, src1}) F6 /3(src2) \
        | w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) F7 /3(src2) \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) F7 /3(src2) \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) F7 /3(src2)"
)]
#[derive(PartialEq)]
pub struct NegNfRr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
