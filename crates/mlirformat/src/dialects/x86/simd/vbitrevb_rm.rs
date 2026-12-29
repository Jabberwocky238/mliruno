use super::*;

/// `vbitrevb`（寄存器、内存）
#[mlir::op(
    "x86.vbitrevb_rm",
    asmfmt = "vbitrevb $dst:xmm1 {k1}{z}, $addr:m128 \
        | vbitrevb $dst:ymm1 {k1}{z}, $addr:m256 \
        | vbitrevb $dst:zmm1 {k1}{z}, $addr:m512",
    mcfmt = "EVEX.128.MAP6.W0 81 /r(dst, addr) \
        | EVEX.256.MAP6.W0 81 /r(dst, addr) \
        | EVEX.512.MAP6.W0 81 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VbitrevbRm {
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
