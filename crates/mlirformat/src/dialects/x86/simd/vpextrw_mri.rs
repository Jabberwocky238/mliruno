use super::*;

/// `vpextrw`（内存、寄存器、立即数）
#[mlir::op(
    "x86.vpextrw_mri",
    asmfmt = "vpextrw $addr:m16, $src1:xmm2, $imm:imm8 \
        | vpextrw $addr:m16, $src1:xmm2, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.WIG 15 /r(src1, addr) ib(imm) \
        | EVEX.128.66.0F3A.W0 15 /r(src1, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpextrwMri {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
}
