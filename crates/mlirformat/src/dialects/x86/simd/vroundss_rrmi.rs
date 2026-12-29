use super::*;

/// `vroundss`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vroundss_rrmi",
    asmfmt = "vroundss $dst:xmm1, $src1:xmm2, $addr:m32, $imm:imm8",
    mcfmt = "VEX.LIG.66.0F3A.WIG(src1) 0A /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VroundssRrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
