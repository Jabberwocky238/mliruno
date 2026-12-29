use super::*;

/// `vdppd`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vdppd_rrmi",
    asmfmt = "vdppd $dst:xmm1, $src1:xmm2, $addr:m128, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.WIG(src1) 41 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VdppdRrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
