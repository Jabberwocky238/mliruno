use super::*;

/// `vcvt2ps2phx`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vcvt2ps2phx_rrm",
    asmfmt = "vcvt2ps2phx $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m128/m32bcst \
        | vcvt2ps2phx $dst:ymm1 {k1}{z}, $src1:ymm2, $addr:m256/m32bcst \
        | vcvt2ps2phx $dst:zmm1 {k1}{z}, $src1:zmm2, $addr:m512/m32bcst",
    mcfmt = "EVEX.128.66.0F38.W0(src1) 67 /r(dst, addr) \
        | EVEX.256.66.0F38.W0(src1) 67 /r(dst, addr) \
        | EVEX.512.66.0F38.W0(src1) 67 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvt2ps2phxRrm {
    pub src1: ValueId,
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
