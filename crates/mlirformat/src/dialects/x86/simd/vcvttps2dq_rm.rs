use super::*;

/// `vcvttps2dq`（寄存器、内存）
#[mlir::op(
    "x86.vcvttps2dq_rm",
    asmfmt = "vcvttps2dq $dst:xmm1, $addr:m128 \
        | vcvttps2dq $dst:ymm1, $addr:m256 \
        | vcvttps2dq $dst:xmm1 {k1}{z}, $addr:m128/m32bcst \
        | vcvttps2dq $dst:ymm1 {k1}{z}, $addr:m256/m32bcst \
        | vcvttps2dq $dst:zmm1 {k1}{z}, $addr:m512/m32bcst",
    mcfmt = "VEX.128.F3.0F.WIG 5B /r(dst, addr) \
        | VEX.256.F3.0F.WIG 5B /r(dst, addr) \
        | EVEX.128.F3.0F.W0 5B /r(dst, addr) \
        | EVEX.256.F3.0F.W0 5B /r(dst, addr) \
        | EVEX.512.F3.0F.W0 5B /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttps2dqRm {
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
