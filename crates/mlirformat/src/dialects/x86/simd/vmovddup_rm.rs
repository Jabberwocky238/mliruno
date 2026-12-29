use super::*;

/// `vmovddup`（寄存器、内存）
#[mlir::op(
    "x86.vmovddup_rm",
    asmfmt = "vmovddup $dst:xmm1, $addr:m64 \
        | vmovddup $dst:ymm1, $addr:m256 \
        | vmovddup $dst:xmm1 {k1}{z}, $addr:m64 \
        | vmovddup $dst:ymm1 {k1}{z}, $addr:m256 \
        | vmovddup $dst:zmm1 {k1}{z}, $addr:m512",
    mcfmt = "VEX.128.F2.0F.WIG 12 /r(dst, addr) \
        | VEX.256.F2.0F.WIG 12 /r(dst, addr) \
        | EVEX.128.F2.0F.W1 12 /r(dst, addr) \
        | EVEX.256.F2.0F.W1 12 /r(dst, addr) \
        | EVEX.512.F2.0F.W1 12 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovddupRm {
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
