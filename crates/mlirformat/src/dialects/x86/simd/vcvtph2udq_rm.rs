use super::*;

/// `vcvtph2udq`（寄存器、内存）
#[mlir::op(
    "x86.vcvtph2udq_rm",
    asmfmt = "vcvtph2udq $dst:xmm1 {k1}{z}, $addr:m64/m16bcst \
        | vcvtph2udq $dst:ymm1 {k1}{z}, $addr:m128/m16bcst \
        | vcvtph2udq $dst:zmm1 {k1}{z}, $addr:m256/m16bcst",
    mcfmt = "EVEX.128.MAP5.W0 79 /r(dst, addr) \
        | EVEX.256.MAP5.W0 79 /r(dst, addr) \
        | EVEX.512.MAP5.W0 79 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtph2udqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
