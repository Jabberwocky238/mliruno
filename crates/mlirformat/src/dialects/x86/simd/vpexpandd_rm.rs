use super::*;

/// `vpexpandd`（寄存器、内存）
#[mlir::op(
    "x86.vpexpandd_rm",
    asmfmt = "vpexpandd $dst:xmm1 {k1}{z}, $addr:m128 \
        | vpexpandd $dst:ymm1 {k1}{z}, $addr:m256 \
        | vpexpandd $dst:zmm1 {k1}{z}, $addr:m512",
    mcfmt = "EVEX.128.66.0F38.W0 89 /r(dst, addr) disp8*4 \
        | EVEX.256.66.0F38.W0 89 /r(dst, addr) disp8*4 \
        | EVEX.512.66.0F38.W0 89 /r(dst, addr) disp8*4",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpexpanddRm {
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
