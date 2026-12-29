use super::*;

/// `vpblendw`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vpblendw_rrmi",
    asmfmt = "vpblendw $dst:xmm1, $src1:xmm2, $addr:m128, $imm:imm8 \
        | vpblendw $dst:ymm1, $src1:ymm2, $addr:m256, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.WIG(src1) 0E /r(dst, addr) ib(imm) \
        | VEX.256.66.0F3A.WIG(src1) 0E /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpblendwRrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
