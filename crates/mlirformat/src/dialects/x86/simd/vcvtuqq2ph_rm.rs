use super::*;

/// `vcvtuqq2ph`（寄存器、内存）
#[mlir::op(
    "x86.vcvtuqq2ph_rm",
    asmfmt = "vcvtuqq2ph $dst:xmm1 {k1}{z}, $addr:m128/m64bcst \
        | vcvtuqq2ph $dst:xmm1 {k1}{z}, $addr:m256/m64bcst \
        | vcvtuqq2ph $dst:xmm1 {k1}{z}, $addr:m512/m64bcst",
    mcfmt = "EVEX.128.F2.MAP5.W1 7A /r(dst, addr) \
        | EVEX.256.F2.MAP5.W1 7A /r(dst, addr) \
        | EVEX.512.F2.MAP5.W1 7A /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtuqq2phRm {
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
