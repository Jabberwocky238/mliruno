use super::*;

/// `vcvttps2udqs`（寄存器、内存）
#[mlir::op(
    "x86.vcvttps2udqs_rm",
    asmfmt = "vcvttps2udqs $dst:xmm1 {k1}{z}, $addr:m128/m32bcst \
        | vcvttps2udqs $dst:ymm1 {k1}{z}, $addr:m256/m32bcst \
        | vcvttps2udqs $dst:zmm1 {k1}{z}, $addr:m512/m32bcst",
    mcfmt = "EVEX.128.MAP5.W0 6C /r(dst, addr) \
        | EVEX.256.MAP5.W0 6C /r(dst, addr) \
        | EVEX.512.MAP5.W0 6C /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttps2udqsRm {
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
