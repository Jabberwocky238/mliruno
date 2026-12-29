use super::*;

/// `vpcomuq`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vpcomuq_rrmi",
    asmfmt = "vpcomuq $dst:xmm1, $src1:xmm2, $addr:m128, $imm:imm8",
    mcfmt = "XOP.128.08.W0(src1) EF /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcomuqRrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
