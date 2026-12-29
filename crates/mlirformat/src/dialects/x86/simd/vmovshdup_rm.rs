use super::*;

/// `vmovshdup`（寄存器、内存）
#[mlir::op(
    "x86.vmovshdup_rm",
    asmfmt = "vmovshdup $dst:xmm1, $addr:m128 \
        | vmovshdup $dst:ymm1, $addr:m256 \
        | vmovshdup $dst:xmm1 {k1}{z}, $addr:m128 \
        | vmovshdup $dst:ymm1 {k1}{z}, $addr:m256 \
        | vmovshdup $dst:zmm1 {k1}{z}, $addr:m512",
    mcfmt = "VEX.128.F3.0F.WIG 16 /r(dst, addr) \
        | VEX.256.F3.0F.WIG 16 /r(dst, addr) \
        | EVEX.128.F3.0F.W0 16 /r(dst, addr) \
        | EVEX.256.F3.0F.W0 16 /r(dst, addr) \
        | EVEX.512.F3.0F.W0 16 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovshdupRm {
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
