use super::*;

/// `vpmovdb`（内存、寄存器）
#[mlir::op(
    "x86.vpmovdb_mr",
    asmfmt = "vpmovdb $addr:m32 {k1}, $src1:xmm2 \
        | vpmovdb $addr:m64 {k1}, $src1:ymm2 \
        | vpmovdb $addr:m128 {k1}, $src1:zmm2",
    mcfmt = "EVEX.128.F3.0F38.W0 31 /r(src1, addr) \
        | EVEX.256.F3.0F38.W0 31 /r(src1, addr) \
        | EVEX.512.F3.0F38.W0 31 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpmovdbMr {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
