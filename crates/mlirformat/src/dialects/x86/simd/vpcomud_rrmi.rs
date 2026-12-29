use super::*;

/// `vpcomud`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vpcomud_rrmi",
    asmfmt = "vpcomud $dst:xmm1, $src1:xmm2, $addr:m128, $imm:imm8",
    mcfmt = "XOP.128.08.W0(src1) EE /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcomudRrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
