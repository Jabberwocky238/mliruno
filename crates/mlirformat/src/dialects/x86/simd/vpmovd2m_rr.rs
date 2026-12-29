use super::*;

/// `vpmovd2m`（寄存器、寄存器）
#[mlir::op(
    "x86.vpmovd2m_rr",
    asmfmt = "vpmovd2m $dst:k1, $src1:xmm2 \
        | vpmovd2m $dst:k1, $src1:ymm2 \
        | vpmovd2m $dst:k1, $src1:zmm2",
    mcfmt = "EVEX.128.F3.0F38.W0 39 /r(dst, src1) \
        | EVEX.256.F3.0F38.W0 39 /r(dst, src1) \
        | EVEX.512.F3.0F38.W0 39 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Vpmovd2mRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
