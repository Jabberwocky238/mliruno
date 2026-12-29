use super::*;

/// `vcvtudq2ph`（寄存器、内存）
#[mlir::op(
    "x86.vcvtudq2ph_rm",
    asmfmt = "vcvtudq2ph $dst:xmm1 {k1}{z}, $addr:m128/m32bcst \
        | vcvtudq2ph $dst:xmm1 {k1}{z}, $addr:m256/m32bcst \
        | vcvtudq2ph $dst:ymm1 {k1}{z}, $addr:m512/m32bcst",
    mcfmt = "EVEX.128.F2.MAP5.W0 7A /r(dst, addr) \
        | EVEX.256.F2.MAP5.W0 7A /r(dst, addr) \
        | EVEX.512.F2.MAP5.W0 7A /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtudq2phRm {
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
