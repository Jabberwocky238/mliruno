use super::*;

/// `vpexpandq`（寄存器、内存）
#[mlir::op(
    "x86.vpexpandq_rm",
    asmfmt = "vpexpandq $dst:xmm1 {k1}{z}, $addr:m128 \
        | vpexpandq $dst:ymm1 {k1}{z}, $addr:m256 \
        | vpexpandq $dst:zmm1 {k1}{z}, $addr:m512",
    mcfmt = "EVEX.128.66.0F38.W1 89 /r(dst, addr) disp8*8 \
        | EVEX.256.66.0F38.W1 89 /r(dst, addr) disp8*8 \
        | EVEX.512.66.0F38.W1 89 /r(dst, addr) disp8*8",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpexpandqRm {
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
