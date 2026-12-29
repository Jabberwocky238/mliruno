use super::*;

/// `vcmpss`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vcmpss_rrmi",
    asmfmt = "vcmpss $dst:xmm1, $src1:xmm2, $addr:m32, $imm:imm8",
    mcfmt = "VEX.LIG.F3.0F.WIG(src1) C2 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VcmpssRrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
