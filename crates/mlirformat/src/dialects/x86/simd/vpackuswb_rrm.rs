use super::*;

/// `vpackuswb`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vpackuswb_rrm",
    asmfmt = "vpackuswb $dst:xmm1, $src1:xmm2, $addr:m128 \
        | vpackuswb $dst:ymm1, $src1:ymm2, $addr:m256 \
        | vpackuswb $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m128 \
        | vpackuswb $dst:ymm1 {k1}{z}, $src1:ymm2, $addr:m256 \
        | vpackuswb $dst:zmm1 {k1}{z}, $src1:zmm2, $addr:m512",
    mcfmt = "VEX.128.66.0F.WIG(src1) 67 /r(dst, addr) \
        | VEX.256.66.0F.WIG(src1) 67 /r(dst, addr) \
        | EVEX.128.66.0F.W0(src1) 67 /r(dst, addr) \
        | EVEX.256.66.0F.W0(src1) 67 /r(dst, addr) \
        | EVEX.512.66.0F.W0(src1) 67 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpackuswbRrm {
    pub src1: ValueId,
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
