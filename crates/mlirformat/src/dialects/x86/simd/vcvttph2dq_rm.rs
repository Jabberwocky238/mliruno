use super::*;

/// `vcvttph2dq`（寄存器、内存）
#[mlir::op(
    "x86.vcvttph2dq_rm",
    asmfmt = "vcvttph2dq $dst:xmm1 {k1}{z}, $addr:m64/m16bcst \
        | vcvttph2dq $dst:ymm1 {k1}{z}, $addr:m128/m16bcst \
        | vcvttph2dq $dst:zmm1 {k1}{z}, $addr:m256/m16bcst",
    mcfmt = "EVEX.128.F3.MAP5.W0 5B /r(dst, addr) \
        | EVEX.256.F3.MAP5.W0 5B /r(dst, addr) \
        | EVEX.512.F3.MAP5.W0 5B /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttph2dqRm {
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
