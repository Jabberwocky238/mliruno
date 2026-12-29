use super::*;

/// `vpinsrw`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vpinsrw_rrmi",
    asmfmt = "vpinsrw $dst:xmm1, $src1:xmm2, $addr:m16, $imm:imm8 \
        | vpinsrw $dst:xmm1, $src1:xmm2, $addr:m16, $imm:imm8",
    mcfmt = "VEX.128.66.0F.WIG(src1) C4 /r(dst, addr) ib(imm) \
        | EVEX.128.66.0F.W0(src1) C4 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpinsrwRrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
