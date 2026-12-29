use super::*;

/// `vsm3rnds2`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vsm3rnds2_rrmi",
    asmfmt = "vsm3rnds2 $dst:xmm1, $src2:xmm2, $addr:m128, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.W0(src2) DE /r({dst, src1}, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vsm3rnds2Rrmi {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
