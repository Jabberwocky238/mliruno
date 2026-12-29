use super::*;

/// `vcvtps2pd`（寄存器、内存）
#[mlir::op(
    "x86.vcvtps2pd_rm",
    asmfmt = "vcvtps2pd $dst:xmm1, $addr:m64 \
        | vcvtps2pd $dst:ymm1, $addr:m128 \
        | vcvtps2pd $dst:xmm1 {k1}{z}, $addr:m64/m32bcst \
        | vcvtps2pd $dst:ymm1 {k1}{z}, $addr:m128/m32bcst \
        | vcvtps2pd $dst:zmm1 {k1}{z}, $addr:m256/m32bcst",
    mcfmt = "VEX.128.0F.WIG 5A /r(dst, addr) \
        | VEX.256.0F.WIG 5A /r(dst, addr) \
        | EVEX.128.0F.W0 5A /r(dst, addr) \
        | EVEX.256.0F.W0 5A /r(dst, addr) \
        | EVEX.512.0F.W0 5A /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtps2pdRm {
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
