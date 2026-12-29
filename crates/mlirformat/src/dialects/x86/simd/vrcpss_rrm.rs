use super::*;

/// `vrcpss`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vrcpss_rrm",
    asmfmt = "vrcpss $dst:xmm1, $src1:xmm2, $addr:m32",
    mcfmt = "VEX.LIG.F3.0F.WIG(src1) 53 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VrcpssRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
