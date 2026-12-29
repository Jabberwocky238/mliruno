use super::*;

/// `v4fnmaddss`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.v4fnmaddss_rrm",
    asmfmt = "v4fnmaddss $dst:xmm1 {k1}{z}, $src2:xmm2, $addr:m128",
    mcfmt = "EVEX.LIG.F2.0F38.W0(src2) AB /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct V4fnmaddssRrm {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub zero: bool,
    #[dtype]
    pub dst: Vreg,
}
