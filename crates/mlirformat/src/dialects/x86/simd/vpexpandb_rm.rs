use super::*;

/// `vpexpandb`（寄存器、内存）
#[mlir::op(
    "x86.vpexpandb_rm",
    asmfmt = "vpexpandb $dst:xmm1 {k1}{z}, $addr:m128 \
        | vpexpandb $dst:ymm1 {k1}{z}, $addr:m256 \
        | vpexpandb $dst:zmm1 {k1}{z}, $addr:m512",
    mcfmt = "EVEX.128.66.0F38.W0 62 /r(dst, addr) disp8*1 \
        | EVEX.256.66.0F38.W0 62 /r(dst, addr) disp8*1 \
        | EVEX.512.66.0F38.W0 62 /r(dst, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpexpandbRm {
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
