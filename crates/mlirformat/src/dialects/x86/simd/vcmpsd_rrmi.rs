use super::*;

/// `vcmpsd`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vcmpsd_rrmi",
    asmfmt = "vcmpsd $dst:xmm1, $src1:xmm2, $addr:m64, $imm:imm8",
    mcfmt = "VEX.LIG.F2.0F.WIG(src1) C2 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VcmpsdRrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
