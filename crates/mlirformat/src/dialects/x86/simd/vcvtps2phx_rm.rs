use super::*;

/// `vcvtps2phx`（寄存器、内存）
#[mlir::op(
    "x86.vcvtps2phx_rm",
    asmfmt = "vcvtps2phx $dst:xmm1 {k1}{z}, $addr:m128/m32bcst \
        | vcvtps2phx $dst:xmm1 {k1}{z}, $addr:m256/m32bcst \
        | vcvtps2phx $dst:ymm1 {k1}{z}, $addr:m512/m32bcst",
    mcfmt = "EVEX.128.66.MAP5.W0 1D /r(dst, addr) \
        | EVEX.256.66.MAP5.W0 1D /r(dst, addr) \
        | EVEX.512.66.MAP5.W0 1D /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtps2phxRm {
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
