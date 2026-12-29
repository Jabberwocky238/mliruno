use super::*;

/// `vpmovdb`（寄存器、寄存器）
#[mlir::op(
    "x86.vpmovdb_rr",
    asmfmt = "vpmovdb $dst:xmm1 {k1}{z}, $src1:xmm2 \
        | vpmovdb $dst:xmm1 {k1}{z}, $src1:ymm2 \
        | vpmovdb $dst:xmm1 {k1}{z}, $src1:zmm2",
    mcfmt = "EVEX.128.F3.0F38.W0 31 /r(src1, dst) \
        | EVEX.256.F3.0F38.W0 31 /r(src1, dst) \
        | EVEX.512.F3.0F38.W0 31 /r(src1, dst)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpmovdbRr {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
