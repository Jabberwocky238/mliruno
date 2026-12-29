use super::*;

/// `vpinsrb`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vpinsrb_rrmi",
    asmfmt = "vpinsrb $dst:xmm1, $src1:xmm2, $addr:m8, $imm:imm8 \
        | vpinsrb $dst:xmm1, $src1:xmm2, $addr:m8, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.WIG(src1) 20 /r(dst, addr) ib(imm) \
        | EVEX.128.66.0F3A.W0(src1) 20 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpinsrbRrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
