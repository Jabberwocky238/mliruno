use super::*;

/// `vcvtw2ph`（寄存器、内存）
#[mlir::op(
    "x86.vcvtw2ph_rm",
    asmfmt = "vcvtw2ph $dst:xmm1 {k1}{z}, $addr:m128/m16bcst \
        | vcvtw2ph $dst:ymm1 {k1}{z}, $addr:m256/m16bcst \
        | vcvtw2ph $dst:zmm1 {k1}{z}, $addr:m512/m16bcst",
    mcfmt = "EVEX.128.F3.MAP5.W0 7D /r(dst, addr) \
        | EVEX.256.F3.MAP5.W0 7D /r(dst, addr) \
        | EVEX.512.F3.MAP5.W0 7D /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtw2phRm {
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
