use super::*;

/// `vcvthf82ph`（寄存器、内存）
#[mlir::op(
    "x86.vcvthf82ph_rm",
    asmfmt = "vcvthf82ph $dst:xmm1 {k1}{z}, $addr:m64 \
        | vcvthf82ph $dst:ymm1 {k1}{z}, $addr:m128 \
        | vcvthf82ph $dst:zmm1 {k1}{z}, $addr:m256",
    mcfmt = "EVEX.128.F2.MAP5.W0 1E /r(dst, addr) \
        | EVEX.256.F2.MAP5.W0 1E /r(dst, addr) \
        | EVEX.512.F2.MAP5.W0 1E /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvthf82phRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
