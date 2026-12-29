use super::*;

/// `vcvtsh2sd`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vcvtsh2sd_rrm",
    asmfmt = "vcvtsh2sd $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m16",
    mcfmt = "EVEX.LIG.F3.MAP5.W0(src1) 5A /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtsh2sdRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub zero: bool,
    #[dtype]
    pub dst: Vreg,
}
