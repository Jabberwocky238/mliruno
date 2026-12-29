use super::*;

/// `vcvtuqq2pd`（寄存器、内存）
#[mlir::op(
    "x86.vcvtuqq2pd_rm",
    asmfmt = "vcvtuqq2pd $dst:xmm1 {k1}{z}, $addr:m128/m64bcst \
        | vcvtuqq2pd $dst:ymm1 {k1}{z}, $addr:m256/m64bcst \
        | vcvtuqq2pd $dst:zmm1 {k1}{z}, $addr:m512/m64bcst",
    mcfmt = "EVEX.128.F3.0F.W1 7A /r(dst, addr) \
        | EVEX.256.F3.0F.W1 7A /r(dst, addr) \
        | EVEX.512.F3.0F.W1 7A /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtuqq2pdRm {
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
