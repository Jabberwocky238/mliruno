use super::*;

/// `vpmovb2m`（寄存器、寄存器）
#[mlir::op(
    "x86.vpmovb2m_rr",
    asmfmt = "vpmovb2m $dst:k1, $src1:xmm2 \
        | vpmovb2m $dst:k1, $src1:ymm2 \
        | vpmovb2m $dst:k1, $src1:zmm2",
    mcfmt = "EVEX.128.F3.0F38.W0 29 /r(dst, src1) \
        | EVEX.256.F3.0F38.W0 29 /r(dst, src1) \
        | EVEX.512.F3.0F38.W0 29 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct Vpmovb2mRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
