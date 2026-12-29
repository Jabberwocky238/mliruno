use super::*;

/// `vshufpd`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vshufpd_rrmi",
    asmfmt = "vshufpd $dst:xmm1, $src1:xmm2, $addr:m128, $imm:imm8 \
        | vshufpd $dst:ymm1, $src1:ymm2, $addr:m256, $imm:imm8 \
        | vshufpd $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m128/m64bcst, $imm:imm8 \
        | vshufpd $dst:ymm1 {k1}{z}, $src1:ymm2, $addr:m256/m64bcst, $imm:imm8 \
        | vshufpd $dst:zmm1 {k1}{z}, $src1:zmm2, $addr:m512/m64bcst, $imm:imm8",
    mcfmt = "VEX.128.66.0F.WIG(src1) C6 /r(dst, addr) ib(imm) \
        | VEX.256.66.0F.WIG(src1) C6 /r(dst, addr) ib(imm) \
        | EVEX.128.66.0F.W1(src1) C6 /r(dst, addr) ib(imm) \
        | EVEX.256.66.0F.W1(src1) C6 /r(dst, addr) ib(imm) \
        | EVEX.512.66.0F.W1(src1) C6 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VshufpdRrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub msize: u16,
    pub imm: i64,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
