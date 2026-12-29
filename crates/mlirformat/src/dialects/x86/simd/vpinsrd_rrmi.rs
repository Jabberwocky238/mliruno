use super::*;

/// `vpinsrd`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vpinsrd_rrmi",
    asmfmt = "vpinsrd $dst:xmm1, $src1:xmm2, $addr:m32, $imm:imm8 \
        | vpinsrd $dst:xmm1, $src1:xmm2, $addr:m32, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.W0(src1) 22 /r(dst, addr) ib(imm) \
        | EVEX.128.66.0F3A.W0(src1) 22 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpinsrdRrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
