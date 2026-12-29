use super::*;

/// `vpextrb`（内存、寄存器、立即数）
#[mlir::op(
    "x86.vpextrb_mri",
    asmfmt = "vpextrb $addr:m8, $src1:xmm2, $imm:imm8 \
        | vpextrb $addr:m8, $src1:xmm2, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.WIG 14 /r(src1, addr) ib(imm) \
        | EVEX.128.66.0F3A.W0 14 /r(src1, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpextrbMri {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
}
