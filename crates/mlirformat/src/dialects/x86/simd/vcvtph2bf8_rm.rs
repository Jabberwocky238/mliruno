use super::*;

/// `vcvtph2bf8`（寄存器、内存）
#[mlir::op(
    "x86.vcvtph2bf8_rm",
    asmfmt = "vcvtph2bf8 $dst:xmm1 {k1}{z}, $addr:m128/m16bcst \
        | vcvtph2bf8 $dst:xmm1 {k1}{z}, $addr:m256/m16bcst \
        | vcvtph2bf8 $dst:ymm1 {k1}{z}, $addr:m512/m16bcst",
    mcfmt = "EVEX.128.F3.0F38.W0 74 /r(dst, addr) \
        | EVEX.256.F3.0F38.W0 74 /r(dst, addr) \
        | EVEX.512.F3.0F38.W0 74 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtph2bf8Rm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub msize: u16,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
