use super::*;

/// `vcvtqq2ph`（寄存器、内存）
#[mlir::op(
    "x86.vcvtqq2ph_rm",
    asmfmt = "vcvtqq2ph $dst:xmm1 {k1}{z}, $addr:m128/m64bcst \
        | vcvtqq2ph $dst:xmm1 {k1}{z}, $addr:m256/m64bcst \
        | vcvtqq2ph $dst:xmm1 {k1}{z}, $addr:m512/m64bcst",
    mcfmt = "EVEX.128.MAP5.W1 5B /r(dst, addr) \
        | EVEX.256.MAP5.W1 5B /r(dst, addr) \
        | EVEX.512.MAP5.W1 5B /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtqq2phRm {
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
