use super::*;

/// `vcvtdq2pd`（寄存器、内存）
#[mlir::op(
    "x86.vcvtdq2pd_rm",
    asmfmt = "vcvtdq2pd $dst:xmm1, $addr:m64 \
        | vcvtdq2pd $dst:ymm1, $addr:m128 \
        | vcvtdq2pd $dst:xmm1 {k1}{z}, $addr:m64/m32bcst \
        | vcvtdq2pd $dst:ymm1 {k1}{z}, $addr:m128/m32bcst \
        | vcvtdq2pd $dst:zmm1 {k1}{z}, $addr:m256/m32bcst",
    mcfmt = "VEX.128.F3.0F.WIG E6 /r(dst, addr) \
        | VEX.256.F3.0F.WIG E6 /r(dst, addr) \
        | EVEX.128.F3.0F.W0 E6 /r(dst, addr) \
        | EVEX.256.F3.0F.W0 E6 /r(dst, addr) \
        | EVEX.512.F3.0F.W0 E6 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtdq2pdRm {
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
