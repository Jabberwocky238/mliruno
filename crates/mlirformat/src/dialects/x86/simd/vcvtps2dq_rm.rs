use super::*;

/// `vcvtps2dq`（寄存器、内存）
#[mlir::op(
    "x86.vcvtps2dq_rm",
    asmfmt = "vcvtps2dq $dst:xmm1, $addr:m128 \
        | vcvtps2dq $dst:ymm1, $addr:m256 \
        | vcvtps2dq $dst:xmm1 {k1}{z}, $addr:m128/m32bcst \
        | vcvtps2dq $dst:ymm1 {k1}{z}, $addr:m256/m32bcst \
        | vcvtps2dq $dst:zmm1 {k1}{z}, $addr:m512/m32bcst",
    mcfmt = "VEX.128.66.0F.WIG 5B /r(dst, addr) \
        | VEX.256.66.0F.WIG 5B /r(dst, addr) \
        | EVEX.128.66.0F.W0 5B /r(dst, addr) \
        | EVEX.256.66.0F.W0 5B /r(dst, addr) \
        | EVEX.512.66.0F.W0 5B /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtps2dqRm {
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
