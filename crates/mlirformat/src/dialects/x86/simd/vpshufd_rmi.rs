use super::*;

/// `vpshufd`（寄存器、内存、立即数）
#[mlir::op(
    "x86.vpshufd_rmi",
    asmfmt = "vpshufd $dst:xmm1, $addr:m128, $imm:imm8 \
        | vpshufd $dst:ymm1, $addr:m256, $imm:imm8 \
        | vpshufd $dst:xmm1 {k1}{z}, $addr:m128/m32bcst, $imm:imm8 \
        | vpshufd $dst:ymm1 {k1}{z}, $addr:m256/m32bcst, $imm:imm8 \
        | vpshufd $dst:zmm1 {k1}{z}, $addr:m512/m32bcst, $imm:imm8",
    mcfmt = "VEX.128.66.0F.WIG 70 /r(dst, addr) ib(imm) \
        | VEX.256.66.0F.WIG 70 /r(dst, addr) ib(imm) \
        | EVEX.128.66.0F.W0 70 /r(dst, addr) ib(imm) \
        | EVEX.256.66.0F.W0 70 /r(dst, addr) ib(imm) \
        | EVEX.512.66.0F.W0 70 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpshufdRmi {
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
