use super::*;

/// `vpinsrq`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vpinsrq_rrmi",
    asmfmt = "vpinsrq $dst:xmm1, $src1:xmm2, $addr:m64, $imm:imm8 \
        | vpinsrq $dst:xmm1, $src1:xmm2, $addr:m64, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.W1(src1) 22 /r(dst, addr) ib(imm) \
        | EVEX.128.66.0F3A.W1(src1) 22 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpinsrqRrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
