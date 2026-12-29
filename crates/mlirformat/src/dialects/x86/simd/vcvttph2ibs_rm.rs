use super::*;

/// `vcvttph2ibs`（寄存器、内存）
#[mlir::op(
    "x86.vcvttph2ibs_rm",
    asmfmt = "vcvttph2ibs $dst:xmm1 {k1}{z}, $addr:m128/m16bcst \
        | vcvttph2ibs $dst:ymm1 {k1}{z}, $addr:m256/m16bcst \
        | vcvttph2ibs $dst:zmm1 {k1}{z}, $addr:m512/m16bcst",
    mcfmt = "EVEX.128.MAP5.W0 68 /r(dst, addr) \
        | EVEX.256.MAP5.W0 68 /r(dst, addr) \
        | EVEX.512.MAP5.W0 68 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttph2ibsRm {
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
