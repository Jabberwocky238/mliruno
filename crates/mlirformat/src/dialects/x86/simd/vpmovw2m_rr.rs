use super::*;

/// `vpmovw2m`（寄存器、寄存器）
#[mlir::op(
    "x86.vpmovw2m_rr",
    asmfmt = "vpmovw2m $dst:k1, $src1:xmm2 \
        | vpmovw2m $dst:k1, $src1:ymm2 \
        | vpmovw2m $dst:k1, $src1:zmm2",
    mcfmt = "EVEX.128.F3.0F38.W1 29 /r(dst, src1) \
        | EVEX.256.F3.0F38.W1 29 /r(dst, src1) \
        | EVEX.512.F3.0F38.W1 29 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Vpmovw2mRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
