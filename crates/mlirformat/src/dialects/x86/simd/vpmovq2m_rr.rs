use super::*;

/// `vpmovq2m`（寄存器、寄存器）
#[mlir::op(
    "x86.vpmovq2m_rr",
    asmfmt = "vpmovq2m $dst:k1, $src1:xmm2 \
        | vpmovq2m $dst:k1, $src1:ymm2 \
        | vpmovq2m $dst:k1, $src1:zmm2",
    mcfmt = "EVEX.128.F3.0F38.W1 39 /r(dst, src1) \
        | EVEX.256.F3.0F38.W1 39 /r(dst, src1) \
        | EVEX.512.F3.0F38.W1 39 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Vpmovq2mRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
