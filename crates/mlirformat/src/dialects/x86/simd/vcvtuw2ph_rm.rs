use super::*;

/// `vcvtuw2ph`（寄存器、内存）
#[mlir::op(
    "x86.vcvtuw2ph_rm",
    asmfmt = "vcvtuw2ph $dst:xmm1 {k1}{z}, $addr:m128/m16bcst \
        | vcvtuw2ph $dst:ymm1 {k1}{z}, $addr:m256/m16bcst \
        | vcvtuw2ph $dst:zmm1 {k1}{z}, $addr:m512/m16bcst",
    mcfmt = "EVEX.128.F2.MAP5.W0 7D /r(dst, addr) \
        | EVEX.256.F2.MAP5.W0 7D /r(dst, addr) \
        | EVEX.512.F2.MAP5.W0 7D /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtuw2phRm {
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
