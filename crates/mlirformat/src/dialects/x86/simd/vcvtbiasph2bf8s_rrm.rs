use super::*;

/// `vcvtbiasph2bf8s`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vcvtbiasph2bf8s_rrm",
    asmfmt = "vcvtbiasph2bf8s $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m128/m16bcst \
        | vcvtbiasph2bf8s $dst:xmm1 {k1}{z}, $src1:ymm2, $addr:m256/m16bcst \
        | vcvtbiasph2bf8s $dst:ymm1 {k1}{z}, $src1:zmm2, $addr:m512/m16bcst",
    mcfmt = "EVEX.128.MAP5.W0(src1) 74 /r(dst, addr) \
        | EVEX.256.MAP5.W0(src1) 74 /r(dst, addr) \
        | EVEX.512.MAP5.W0(src1) 74 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtbiasph2bf8sRrm {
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
