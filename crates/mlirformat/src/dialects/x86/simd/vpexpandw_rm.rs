use super::*;

/// `vpexpandw`（寄存器、内存）
#[mlir::op(
    "x86.vpexpandw_rm",
    asmfmt = "vpexpandw $dst:xmm1 {k1}{z}, $addr:m128 \
        | vpexpandw $dst:ymm1 {k1}{z}, $addr:m256 \
        | vpexpandw $dst:zmm1 {k1}{z}, $addr:m512",
    mcfmt = "EVEX.128.66.0F38.W1 62 /r(dst, addr) disp8*2 \
        | EVEX.256.66.0F38.W1 62 /r(dst, addr) disp8*2 \
        | EVEX.512.66.0F38.W1 62 /r(dst, addr) disp8*2",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpexpandwRm {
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
