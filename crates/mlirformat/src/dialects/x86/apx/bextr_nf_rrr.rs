use super::*;

/// `bextr`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.bextr_nf_rrr",
    asmfmt = "{nf} bextr $dst:r32, $src1:r32, $src2:r32 \
        | {nf} bextr $dst:r64, $src1:r64, $src2:r64",
    mcfmt = "EVEX.128.0F38.W0.NF(src2) F7 /r(dst, src1) \
        | EVEX.128.0F38.W1.NF(src2) F7 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct BextrNfRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
