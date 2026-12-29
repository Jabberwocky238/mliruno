use super::*;

/// `vcvtqq2pd`（寄存器、内存）
#[mlir::op(
    "x86.vcvtqq2pd_rm",
    asmfmt = "vcvtqq2pd $dst:xmm1 {k1}{z}, $addr:m128/m64bcst \
        | vcvtqq2pd $dst:ymm1 {k1}{z}, $addr:m256/m64bcst \
        | vcvtqq2pd $dst:zmm1 {k1}{z}, $addr:m512/m64bcst",
    mcfmt = "EVEX.128.F3.0F.W1 E6 /r(dst, addr) \
        | EVEX.256.F3.0F.W1 E6 /r(dst, addr) \
        | EVEX.512.F3.0F.W1 E6 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtqq2pdRm {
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
